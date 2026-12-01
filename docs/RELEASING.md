# Releasing

Releases use [release-please](https://github.com/googleapis/release-please). Commit messages follow Conventional Commits, and they decide the next version.

## How a release happens
1. Merge pull requests into `main`. A `feat:` or `fix:` commit makes release-please open or update the release PR, "chore(main): release X.Y.Z". It holds the version bump and the changelog.
2. The release workflow updates `Cargo.lock` and `app/src-tauri/Cargo.lock` on the release PR. Then it starts CI and the desktop app checks on it, because `main` requires them.
3. Merge the release PR. The workflow then:
   - tags `vX.Y.Z` and creates the GitHub release;
   - builds `shelf` for macOS (Apple silicon and Intel), Linux (x86_64, static musl) and Windows (x86_64);
   - builds the desktop app installers with `app-bundles.yml`: a universal macOS `.dmg`, a Windows `.exe` and `.msi`, and a Linux `.AppImage` and `.deb`;
   - uploads each archive and installer with its SHA-256, and `checksums.txt`;
   - writes `latest.json` from the installers' `.sig` files and uploads it. The desktop app reads `releases/latest/download/latest.json` to find updates;
   - publishes to crates.io and npm, and updates the Homebrew tap, when the repository variable `PUBLISH` is `true`. The tap gets the `promptshelf` formula and the `promptshelf-app` cask.

When the app installers fail, the CLI still publishes, and the tap keeps its old cask. A pull request that changes `app-bundles.yml` or `tauri.conf.json` builds the installers as a dry run. Download them from the run's artifacts to try them.

The macOS app is signed with a Developer ID, and Apple notarises the app and the disk image. When a signing secret is missing, the macOS installer fails, and the tap keeps its old cask. To test signing before a release, start the App installers workflow by hand on a branch, with `sign` on. Pull request dry runs are not signed: the app gets an ad-hoc signature. The Windows and Linux installers are not signed.

| Commit type | Version change before 1.0 |
| --- | --- |
| `fix:`, `perf:` | patch |
| `feat:` | minor |
| `feat!:` or `BREAKING CHANGE:` | minor (major after 1.0) |
| `build:`, `ci:`, `docs:`, `chore:`, `test:` | none |

## The first release
v0.1.0 used `"release-as": "0.1.0"` in `release-please-config.json`, because release-please would start at 1.0.0. That line is gone, so later versions follow the commits.

## Where the version lives
release-please updates every file listed in `release-please-config.json`:
- `Cargo.toml`: the lines that end with `# x-release-please-version`.
- `npm/promptshelf/package.json`: `version`.
- `app/src-tauri/Cargo.toml`: the line that ends with `# x-release-please-version`. The desktop app shows this version in Settings → About.
- `app/package.json`: `version`.

`app/src-tauri/tauri.conf.json` has no `version`, so Tauri uses the version in `app/src-tauri/Cargo.toml`. release-please writes JSON files again from the start, and the app's formatter rejects how it writes that file.

The two `Cargo.lock` files hold the versions of the path crates, so the release workflow runs `cargo update --workspace` for each. `app/pnpm-lock.yaml` does not hold the app's own version, so it needs no change.

To check a bump by hand, set a new version in every file above, then run:

```
cargo update --workspace
cargo update --workspace --manifest-path app/src-tauri/Cargo.toml
cargo metadata --locked --format-version 1 --manifest-path app/src-tauri/Cargo.toml > /dev/null
(cd app && vp install --frozen-lockfile)
```

## Secrets
None are stored for crates.io or npm. Both use trusted publishing with GitHub's OIDC identity. The Homebrew tap needs `HOMEBREW_TAP_TOKEN`: a fine-grained token with write access to `ETSoftwareStudio/homebrew-tap` only.

The macOS app needs these secrets to sign and notarise:

| Secret | Value |
| --- | --- |
| `MAC_CERTIFICATE` | The Developer ID Application certificate and its private key, as a `.p12` file in base64 |
| `MAC_CERTIFICATE_PASSWORD` | The password of the `.p12` file |
| `MAC_SIGNING_IDENTITY` | The certificate name, for example `Developer ID Application: <name> (<team id>)` |
| `APPLE_API_KEY_P8` | The App Store Connect API key: the text of the `.p8` file |
| `APPLE_API_KEY_ID` | The ID of that key |
| `APPLE_API_ISSUER` | The issuer ID from App Store Connect → Users and Access → Integrations |

### The updater key
The desktop app installs an update only when its signature matches the public key in `app/src-tauri/tauri.conf.json` (`plugins.updater.pubkey`). The release signs each installer with the private key:

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | The private key: the text of the `.key` file that `tauri signer generate` writes |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The password of that key |

Without the key, the release fails at the app installers. Pull request dry runs build without update files when the key is missing.

Keep a copy of the private key and its password in the studio's password manager. If the key is lost, released apps can not update again: each person must download the next version by hand.

To change the key:
1. Run `vp exec tauri signer generate -w ~/.tauri/promptshelf-updater.key` in `app/`.
2. Put the new public key in `tauri.conf.json`.
3. Set both secrets to the new values.

Apps that have the old public key reject updates signed with the new key. Ship the new public key in a release signed with the old key first.

### Updates
- **Platforms** — `latest.json` names each installer by kind: `darwin-*` for the macOS `.app.tar.gz`, `windows-x86_64-nsis` and `-msi`, `linux-x86_64-appimage` and `-deb`. An app updates with the same kind of installer it came from. `packaging/updater/latest-json.mjs` writes the file.
- **A missing platform** — When one installer fails, `latest.json` leaves it out. Apps on that system find no update until the next release.
- **Homebrew** — The cask says `auto_updates true`, so `brew upgrade` leaves an app that updated itself alone.
- **`shelf`** — The CLI reads `tag_name` of the latest GitHub release. It needs no file in the release.

## Before the first public release
Do these in order. Each one is hard to undo, so a person does them.

1. Scan the whole history: `gitleaks git --redact .` must find nothing.
2. Check that no tracked file names a private repo, a client or a real person. Examples use made-up names only.
3. Switch the repo to public.
4. In `.github/workflows/ci.yml` and `release.yml`, change the macOS runners from `[self-hosted, macOS, ARM64]` to `macos-latest`. Public repos never use the self-hosted runner.
5. Add `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm` to the build matrix.
6. Publish `promptshelf-core` and `promptshelf` to crates.io once by hand (`cargo publish`), because trusted publishing needs the crates to exist. Then add this repo and `release.yml` as a trusted publisher for both crates.
7. Publish the npm package `promptshelf-cli` once by hand from `npm/promptshelf`, then add the trusted publisher for it. npm rejected the name `promptshelf`, because it is too similar to `prompt-shelf`.
8. Create `ETSoftwareStudio/homebrew-tap` and the `HOMEBREW_TAP_TOKEN` secret.
9. Set the repository variable `PUBLISH` to `true`.
