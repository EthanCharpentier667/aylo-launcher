//! Streaming a download to a `.part` file, hashing it on the way, with progress and cancel.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures_util::{Stream, StreamExt};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::AppError;

use super::checksums::sha256_hex;

/// Progress of a download.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub received: u64,
    pub total: u64,
    pub bytes_per_second: u64,
}

/// Limits progress reports to about ten a second, and smooths the speed.
pub struct Throttle {
    every: Duration,
    last: Option<Instant>,
    last_received: u64,
    speed: f64,
}

impl Throttle {
    #[must_use]
    pub fn new(every: Duration) -> Self {
        Self {
            every,
            last: None,
            last_received: 0,
            speed: 0.0,
        }
    }

    /// The progress to report now, or `None` if the last report is too recent (unless `last` is set).
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn tick(&mut self, now: Instant, received: u64, total: u64, last: bool) -> Option<Progress> {
        let Some(previous) = self.last else {
            self.last = Some(now);
            self.last_received = received;
            return Some(Progress {
                received,
                total,
                bytes_per_second: 0,
            });
        };
        let elapsed = now.saturating_duration_since(previous);
        if elapsed < self.every && !last {
            return None;
        }
        let seconds = elapsed.as_secs_f64();
        if seconds > 0.0 {
            let instant = received.saturating_sub(self.last_received) as f64 / seconds;
            self.speed = if self.speed == 0.0 {
                instant
            } else {
                0.3f64.mul_add(instant, 0.7 * self.speed)
            };
        }
        self.last = Some(now);
        self.last_received = received;
        Some(Progress {
            received,
            total,
            bytes_per_second: self.speed.max(0.0) as u64,
        })
    }
}

/// Writes `stream` to `part`, returning the SHA-256 of what was written. `total` is the expected size (0 if
/// unknown). The `.part` file is removed on any failure or cancel.
///
/// # Errors
///
/// [`AppError::Cancelled`] when `cancel` is set, [`AppError::Offline`] when the stream breaks,
/// [`AppError::Checksum`] when fewer or more bytes than `total` arrive, [`AppError::Io`] for the disk.
pub async fn download_to<S, B, E>(
    stream: S,
    total: u64,
    part: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Progress),
) -> Result<String, AppError>
where
    S: Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
{
    let result = write_stream(stream, total, part, cancel, &mut progress).await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(part).await;
    }
    result
}

async fn write_stream<S, B, E>(
    mut stream: S,
    total: u64,
    part: &Path,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<String, AppError>
where
    S: Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
{
    if let Some(parent) = part.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let mut file = tokio::fs::File::create(part).await?;
    let mut hasher = Sha256::new();
    let mut received = 0u64;
    let mut throttle = Throttle::new(Duration::from_millis(100));
    if let Some(p) = throttle.tick(Instant::now(), 0, total, false) {
        progress(p);
    }
    while let Some(chunk) = stream.next().await {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Cancelled);
        }
        let chunk = chunk.map_err(|e| AppError::Offline(format!("The download stopped: {e}.")))?;
        let bytes = chunk.as_ref();
        hasher.update(bytes);
        file.write_all(bytes).await?;
        received += bytes.len() as u64;
        if let Some(p) = throttle.tick(Instant::now(), received, total, false) {
            progress(p);
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::Cancelled);
    }
    file.flush().await?;
    file.sync_all().await?;
    if total != 0 && received != total {
        return Err(AppError::Checksum(format!(
            "The download is incomplete: {received} bytes of {total} arrived."
        )));
    }
    if let Some(p) = throttle.tick(Instant::now(), received, total, true) {
        progress(p);
    }
    Ok(sha256_hex(hasher))
}
