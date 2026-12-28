# Ready OS website

The website is a Rust HTTP application with a desktop-inspired single-page interface. It uses a top panel with a live browser-local clock, dock navigation, and window-style content panels. Rust reads the release catalogue and exposes it as JSON; the browser renders catalogue data using safe DOM APIs.

## Requirements

- Rust stable and Cargo: https://www.rust-lang.org/tools/install
- Internet access for the first Cargo dependency resolution.
- The repository's `site/config/site.json`.

`Cargo.lock` is not committed yet. Cargo generates it on the first build; commit that generated lockfile before production deployment so CI and production resolve the same dependency graph.

## Run locally

From the repository root:

```sh
cd site
cargo fmt --check
cargo test
cargo run
```

Open http://127.0.0.1:3000.

For an optimized build:

```sh
cargo build --release
```

The Rust service serves static files from `site/static/` and reads configuration and release manifests on each API request. New or updated manifests become visible on the next catalogue request. Restart the server after changing the main site configuration.

## Configuration

Edit `config/site.json`:

- `repositories` contains the official Ready OS repository URLs.
- `mirror.base_url` is optional. It is intentionally `null` until a real mirror has been provisioned and tested.
- `mirror.path_template` controls the path appended to the mirror base URL. It supports `{version}` and `{filename}`.
- `listen_address` controls the bind address. The default `127.0.0.1:3000` is suitable for local development.

For deployment, place the application behind an HTTPS reverse proxy. Do not expose a development server directly to the public internet. An alternate configuration file can be selected with `READY_SITE_CONFIG`.

## Routes

| Route | Purpose |
| --- | --- |
| `/` | Desktop-style landing page. |
| `/api/catalog.json` | Machine-readable release, update, app, and screenshot catalogue. |
| `/css/desktop.css` and `/js/desktop.js` | Website styles and browser interactions. |

The browser clock uses the visitor's local timezone. It is not a server timestamp.

## Release catalogue layout

```text
site/
  config/site.json
  gallery/screenshots.json
  releases/
    os/
      v0.1.0/
        release.json
        updates/
          v0.1.1/update.json
      v0.2.0/
        release.json
        updates/
          v0.2.1/update.json
    apps/
      ready-calc/
        v0.1.0/
          app.json
          updates/
            v0.1.1/update.json
  static/
    index.html
    css/desktop.css
    js/desktop.js
    screenshots/
  devlogs/
```

The version in each directory must match the manifest version without the leading `v`. The website validates that relationship and parses versions as Semantic Versioning. Thus `0.2.0` sorts after `0.1.0`, and `0.10.0` sorts after `0.2.0`.

Only manifests with `status: "published"` are eligible for public release display. The checked-in `os/v0.1.0/`, `os/v0.2.0/`, and `apps/ready-calc/v0.1.0/` entries are draft skeletons for the agreed folder layout; they contain no real download assets and remain hidden from the public download/app lists. Generic example JSON files in `releases/examples/` are outside the folders scanned by the website.

### OS release manifest

See `releases/examples/os-release.example.json`. Set the real version, channel, release date, summary, tag, ISO filename, and GitHub asset URL or mirror URL. Add a real SHA-256 checksum computed from the final artefact. Do not use made-up checksums, URLs, file sizes, or release dates.

### OS update manifest

See `releases/examples/os-update.example.json`. Updates are placed under the OS release they update. For example, update `0.1.1` belongs under `os/v0.1.0/updates/v0.1.1/`. The `from_version` must match the parent release, and the update version must be higher.

The actual signed Arch package repository and package archives belong in `readyupdates`. The website manifest is a public index, not a substitute for Pacman repository metadata or package-signature verification.

### App release manifest and app updates

See `releases/examples/app-release.example.json`. Every app release must include `minimum_os_version`. App sources and package distribution belong in `ready_apps`; this site only describes their published versions and links to their source/release locations.

App updates follow the same release-family layout as system updates. For example, an update from `0.1.0` to `0.1.1` for `Ready Calc` belongs at `releases/apps/ready-calc/v0.1.0/updates/v0.1.1/update.json`. Its fields follow the OS update example: `schema_version`, `from_version`, `version`, `status`, `release_date`, `summary`, and optional compatibility/signature metadata. The parent app version must match `from_version`; only `published` updates with a higher SemVer are included. The API reports the effective latest app version and exposes app update history separately.

App updates are nested inside the app's base version folder, and the API calculates the effective app version from the latest published app patch while retaining its update history. A sample update manifest is provided at `releases/examples/app-update.example.json`.

A minimum OS version is compatibility metadata, not proof that the app is trusted. The “Ready OS verified” badge must remain absent until source provenance, review, package signing, publisher ownership, and update controls have been implemented.

## Downloads and mirrors

The exact GitHub asset URL must be supplied in the release manifest. The site does not guess an asset URL from a tag and filename, because that can create a download link to a file that was never uploaded. The release page link can fall back to the configured Ready Releases page.

A mirror link is shown only when either:
- the release manifest contains a valid HTTP(S) `mirror_url`; or
- `mirror.base_url` is configured and the manifest contains a filename that can be used with the configured path template.

The current mirror base URL is intentionally `null`. No mirror is currently configured. Before setting it, upload an actual artefact, verify it, and test the public URL.

SHA-256 is an integrity check only. It does not authenticate the publisher. A future release process should publish detached signatures and distribute public-key fingerprints over an independent trusted channel.

## Gallery

Put screenshots in `static/screenshots/` and add entries to `gallery/screenshots.json`. Use a clear alt description, an accurate caption, and the exact Ready OS version shown in the screenshot. The catalogue reader accepts local paths beginning with `/screenshots/` and rejects parent-directory traversal. The Downloads section filters the same screenshot index by the selected release version, while the Gallery shows the complete registered collection.

## Open-source dependencies

The website uses these Rust crates:

- [Axum](https://github.com/tokio-rs/axum) — HTTP routing and request handling.
- [Serde](https://github.com/serde-rs/serde) and [serde_json](https://github.com/serde-rs/json) — structured configuration and JSON manifests.
- [semver](https://github.com/dtolnay/semver) — correct Semantic Version parsing and comparison.
- [Tokio](https://github.com/tokio-rs/tokio) — asynchronous runtime.
- [tower-http](https://github.com/tower-rs/tower-http) — static-file serving.

Get Rust crates through Cargo/crates.io and inspect their upstream source, licence, maintainers, and transitive dependencies before relying on them. Do not copy third-party source into this repository merely because it is open source.

The website uses system fonts and does not require an external font service. That keeps the interface self-contained and avoids a third-party font request.

## Development logs

Website-specific decisions and actual work are recorded under `devlogs/`. Keep the logs factual: list the commands/tests that were genuinely run and do not claim a successful build or deployment until verified.
