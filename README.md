# Ready OS

> **WARNING: Ready OS is in beta development.** This project is experimental, incomplete, and not a stable operating-system release.

Ready OS is an Arch Linux-based desktop operating system project focused on a familiar, polished desktop experience, a coherent set of first-party utilities, and a transparent update and release process.

The project started rather spontaneously: what began as an idea for a more personal desktop environment grew into a broader operating-system project. The goal is to make the experience feel consistent from the first boot onward, while keeping the underlying system understandable and giving credit to the projects that make it possible.

## Beta notice

Ready OS is actively changing. Features, installers, package layouts, update mechanisms, desktop presets, and release metadata may be incomplete or change without notice.

- Do not use beta builds on machines containing data you cannot afford to lose.
- Back up important files before testing and verify that the backup can be restored.
- A successful boot does not mean every feature is complete or secure.
- No production-security, data-preservation, or compatibility guarantee is made.
- Only use release files published through the official project channels, and verify the published SHA-256 checksum. A checksum detects accidental corruption; it is not a digital signature.
- Do not treat an empty, draft, or example manifest as evidence that a downloadable release exists. The checked-in `0.1.0` / `0.2.0` catalogue entries are layout examples only.

There is currently **no stable-release promise**. The project will clearly label what is implemented, experimental, planned, or unavailable.

## Project repositories

The project is split into focused repositories so operating-system code, package delivery, first-party apps, and public release information do not become tangled.

| Repository | Purpose |
| --- | --- |
| [readyos](https://github.com/serowsour/readyos) | The Arch-based system, build configuration, installer work, system integration, and system-level components. |
| [ready](https://github.com/serowsour/ready) | This repository: the public website, release catalogue, screenshots, site development logs, and release metadata. |
| [readyupdates](https://github.com/serowsour/readyupdates) | The planned Ready OS package/update repository and its package metadata. Package archives and repository databases belong here, not in the website Git history. |
| [ready_apps](https://github.com/serowsour/ready_apps) | The separate home for first-party Ready OS applications and their distribution metadata. |

The repositories are related, but each has its own scope and release history. The website links to them rather than copying their source trees.

## What Ready OS is based on

Ready OS is based on **Arch Linux**. It is not a replacement for, or an official edition of, Arch Linux. Arch Linux and all upstream projects retain their own names, trademarks, copyrights, and licences. Ready OS is an independent project and is not endorsed by the Arch Linux team.

The system uses upstream packages and projects where practical, and adds Ready OS configuration, integration, artwork, and first-party software around them. Desktop environments and applications remain attributable to their original developers.

### Where to obtain open-source software and source code

Prefer the original upstream project and the official package/source channel. Do not fetch random precompiled libraries or copy source code without checking its licence and provenance.

| Source | What it is useful for |
| --- | --- |
| [Arch Linux packages](https://archlinux.org/packages/) | Official binary package catalogue and package metadata. |
| [Arch Linux packaging sources](https://gitlab.archlinux.org/archlinux/packaging/packages) | Packaging recipes and source references for official Arch packages. |
| [Arch Linux GitLab](https://gitlab.archlinux.org/archlinux) | Arch Linux infrastructure and upstream-maintained repositories. |
| [Arch User Repository (AUR)](https://aur.archlinux.org/) | Community build recipes. AUR packages are not official Arch packages and must be reviewed before use. |
| [archinstall](https://github.com/archlinux/archinstall) | Arch Linux installation tooling and source. |
| [crates.io](https://crates.io/) and [docs.rs](https://docs.rs/) | Rust library registry and generated API documentation. Always inspect the crate's licence, maintainers, source repository, and dependency tree. |
| [Rust](https://www.rust-lang.org/) | Official Rust language, toolchain, and installation documentation. |
| [KDE](https://invent.kde.org/), [GNOME](https://gitlab.gnome.org/), [Xfce](https://gitlab.xfce.org/), and [LXQt](https://github.com/lxqt) | Desktop environments and related upstream projects. |
| [GTK](https://gitlab.gnome.org/GNOME/gtk) | GTK toolkit source and development. |
| [Linux kernel](https://git.kernel.org/) | Linux kernel source and documentation. |

For Rust dependencies used by the website, see `site/Cargo.toml`. Cargo resolves packages from crates.io by default; the exact resolved dependency graph should be recorded in `site/Cargo.lock` when the site is built and validated. A crate being available on crates.io does **not** by itself mean it is safe, maintained, or suitable.

## Release and version policy

Ready OS uses Semantic Versioning for published software versions:

- `0.1.0` is an initial beta release.
- `0.1.1` is a patch/update belonging to the `0.1.0` release line.
- `0.2.0` is the next minor release line.
- `0.2.1` is a patch/update belonging to the `0.2.0` release line.

Release folders use a `v` prefix, for example `v0.1.0`, but manifests store the version without the prefix. The website parses versions as Semantic Versioning and compares their numeric components. It must not sort version strings alphabetically: `0.10.0` is newer than `0.2.0`.

The website scans the release folders and reads their JSON manifests. Only entries explicitly marked `published` and containing valid release metadata are eligible for public download display. Example manifests are stored outside the scanned release directories and are never treated as real releases.

### Where files live

- `site/releases/os/<release-version>/release.json` describes an OS release.
- `site/releases/os/<release-version>/updates/<update-version>/update.json` describes an update based on that OS release line.
- `site/releases/apps/<app-id>/<app-version>/app.json` describes a first-party app release, including its minimum supported Ready OS version.
- OS release manifests hold release metadata and GitHub/mirror download URLs. The gallery index stores screenshots with the exact OS version they represent; the Downloads page filters it to the selected release.
- The general gallery is populated through `site/gallery/screenshots.json`.

ISO files, package archives, and large third-party source archives must be published as GitHub Release assets or through a configured mirror/object store. **Do not commit large binary releases to this repository.** Keep checksums, file sizes, source references, and URLs in the manifests. A mirror is optional and is hidden until a real URL is configured.

The `readyupdates` repository is the intended home for actual system package updates. The website repository describes and links to those updates; it is not itself a Pacman repository. The `ready_apps` repository is the intended distribution home for first-party apps.

## Website

The website lives entirely in `site/`. It is a Rust HTTP application that serves a desktop-inspired static interface (HTML, CSS, and JavaScript) and exposes a Rust-powered release catalogue API. The interface has a top panel with a live local clock, dock navigation, and desktop-style content sections.

The Rust service reads the configuration and release manifests from disk, compares published versions using Semantic Versioning, and exposes the result at `/api/catalog.json`. The browser uses that API to populate the Downloads, Apps, and Gallery sections. This is a static frontend served by Rust, not a server-rendered template application.

See [site/README.md](site/README.md) for setup, configuration, folder conventions, and development commands.

## Development status

This repository currently establishes the website and catalogue foundation. A scaffolded page or example manifest does not mean that a release pipeline, mirror, package signatures, app verification workflow, or production hosting has been configured.

The site must be tested before deployment. In particular, validate manifest parsing, version ordering, missing assets, broken mirror configuration, screenshot paths, and download checksums.

## Licence and attribution

Ready OS components must carry their own licence information. Do not assume one licence covers every component in the OS or website. Keep third-party copyright and licence notices with redistributed binaries and source archives, and maintain an accurate component inventory/SBOM for actual releases.

Arch Linux, Linux, Rust, KDE, GNOME, GTK, and all other referenced projects are owned by their respective maintainers. Their mention here is attribution and a description of upstream dependencies, not a claim of ownership or endorsement.
