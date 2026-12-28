# 2026-12-28 — Website and release catalogue foundation

## Goal

Establish the public Ready OS home in the `ready` repository, with a desktop-inspired interface and a version-aware catalogue for operating-system and first-party application releases.

## Implemented in this change

- Added the repository overview and public beta warning.
- Added a Rust website scaffold using Axum, Tokio, Serde, Semantic Versioning, and Tower HTTP static-file serving.
- Added Home, About, System, Downloads, Apps, and Gallery sections.
- Added a top desktop panel with a browser-local clock, dock navigation, and window-style content surfaces.
- Added JSON configuration for the project repositories and an optional download mirror.
- Added catalogue readers for OS release manifests, OS updates, app manifests, app updates, and gallery screenshots.
- App update manifests are grouped under the app's base version; the API exposes update history and calculates the effective latest app version.
- Added Semantic Version ordering and folder/manifest consistency checks.
- Added example manifests that are outside the folders scanned for published releases.
- Added separate GitHub and optional mirror download paths. GitHub asset URLs must be explicitly present in manifests; the site does not guess asset URLs from filenames.
- The Downloads section filters gallery screenshots by the selected OS release version, while the Gallery shows all registered screenshots.
- Added the public catalogue endpoint at `/api/catalog.json`.

## Release layout

OS updates are nested under their base OS release. App releases are grouped by app identifier and version, and must declare `minimum_os_version`. Published entries are selected by parsing Semantic Version values rather than lexicographically sorting directory names.

Large files are not stored in Git. ISO images and package archives belong in GitHub Release assets or an external mirror/object store. The website repository stores the metadata and links.

## Not configured or claimed

- No public ISO is published by this scaffold.
- No mirror endpoint has been supplied or configured.
- No release-signing keys or signature-verification pipeline have been created.
- No package repository has been populated by this website change.
- No “Ready OS verified” trust workflow has been implemented.
- No production hosting or domain has been configured.

## Validation

GitHub Actions run 21 passed on code commit `32589507ee82c5fe9562e35cd9935e16df9cb510`:

- `cargo fmt --all -- --check`
- `cargo test --all-targets`
- `cargo check --all-targets`
- `node --check static/js/desktop.js`
- JSON validation for `config/site.json`, `gallery/screenshots.json`, and all example manifests.
- HTTP smoke test: start the Rust server, request `/api/catalog.json`, validate its JSON response, and request the homepage at `/`.

The Rust tests cover numeric Semantic Version ordering, release-folder/manifest version matching, selecting the newest published OS release while ignoring a higher draft, grouping OS updates, and calculating the effective first-party app version from its published patch updates. All six CI checks passed.

No browser end-to-end/visual test has been performed, and no public hosting or domain has been configured. Do not mark the site as production-ready on the basis of the current scaffold alone.
