# Releasing the launcher

A release is a tag. The workflow builds and signs the bundles and drafts the GitHub Release; a person reads the draft
and publishes it. Installed launchers only see a release once it is published (D9).

## Cut a release

1. Pick the version (SemVer, D11). Set it in `package.json` (`tauri.conf.json` reads it from there) and in
   `src-tauri/Cargo.toml`, then run `cargo check` in `src-tauri/` so `Cargo.lock` follows.
2. Commit: `chore(release): 0.2.0`, with what changed in the body.
3. Tag that commit and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. `.github/workflows/release.yml` runs. Its first job fails if the tag does not match both versions
   (`node scripts/check-version.mjs v0.2.0` checks it locally). Then it builds:

   | Platform | Bundles | Updates through |
   |---|---|---|
   | macOS arm64 and x86_64 | `.app`, `.dmg` | `.app.tar.gz` |
   | Linux x86_64 | `.AppImage`, `.deb` | `.AppImage` |
   | Windows x86_64 | NSIS `-setup.exe` | `-setup.exe` |

   Each update bundle gets a `.sig`, and `latest.json` lists them all.
5. Open the draft release: check the assets (the bundles, their `.sig` files and `latest.json`), write the notes
   (`latest.json` takes its notes from the release body), then **Publish**.

Within 6 hours, running launchers find the update, download it in the background and show a dot in the sidebar. It
installs from Settings > Updates (*Install and restart*), or when the launcher quits.

## Signing

- **Updates**: every update bundle is signed with the launcher's minisign key. The public key is in
  `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`); the private key and its password are the repository secrets
  `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, used only by the release workflow. A launcher
  refuses an update whose signature does not match. Losing the private key means installed launchers can no longer be
  updated: keep a copy somewhere safe. Never commit it.
- **macOS**: the app is signed ad hoc (`bundle.macOS.signingIdentity: "-"`), not with an Apple Developer ID, and is
  not notarised. Gatekeeper blocks the first start: see the README.
- **Windows**: the installer is not code-signed. SmartScreen warns on the first start: see the README.

With real certificates, add them as secrets and to the `tauri-action` step; nothing else changes.

## Updater artifacts

`src-tauri/tauri.release.conf.json` turns on `createUpdaterArtifacts`, which needs the private key, so only the
release workflow passes it (`--config`). A local `pnpm tauri build` makes bundles without update signatures.

## Download page

[tanouminou.com/launcher](https://tanouminou.com/launcher/) is a page of the owner's portfolio
(`EthanCharpentier667/museum-portfolio`, deployed by its own CI). It reads the latest release from the GitHub API in
the browser and offers the installer for the visitor's system, so a new release needs nothing there. It finds the
files by the end of their names (`_aarch64.dmg`, `_x64.dmg`, `_x64-setup.exe`, `_amd64.AppImage`, `_amd64.deb`):
renaming the bundles means updating `lib/launcher.ts` in the portfolio. GitHub Releases stays the only update
endpoint (D9); there is no mirror.

## If something fails

- A failed job leaves a partial draft: delete the draft and the tag, fix, and tag again.
- A published release with a bad update: publish a newer version. Never reuse a version number.
