//! Installing engine versions (LCH-07): download, check against `SHA256SUMS`, extract to a temporary folder, check
//! `manifest.json`, then rename into `<engines>/<version>/` (D7). A failed or cancelled install leaves nothing.

pub mod checksums;
pub mod download;
pub mod extract;
pub mod manifest;
