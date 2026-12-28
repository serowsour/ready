# Release catalogue

This directory contains small JSON manifests, not large release binaries.

## Operating system

Create one directory for each OS release:

```text
os/
  v0.1.0/
    release.json
    updates/
      v0.1.1/
        update.json
  v0.2.0/
    release.json
    updates/
      v0.2.1/
        update.json
```

The version in the folder name (without the optional `v`) must match the `version` in its manifest. The website parses versions using Semantic Versioning and selects the highest entry whose status is exactly `published`.

An update is nested under the release line it updates. Its `from_version` must match that parent release version, and its own version must be higher. The tracked `v0.1.0` and `v0.2.0` OS entries are **draft skeletons** showing the intended layout; they contain no real ISO URL, checksum, or published binary. The website ignores them for public downloads until their status is deliberately changed to `published` after a real release is ready. Generic example manifests also live in `examples/`, outside the paths scanned by the website.

## First-party applications

Create one folder per stable app identifier:

```text
apps/
  ready-calc/
    v0.1.0/
      app.json
      updates/
        v0.1.1/
          update.json
```

Every app release must include `minimum_os_version`. The website lists only the newest published version of each app. App packages and source remain in [ready_apps](https://github.com/serowsour/ready_apps), not in this website repository.

## Publishing checklist

1. Build the actual artefact from the intended source commit.
2. Run the relevant tests and review the release contents.
3. Publish the ISO/package as a GitHub Release asset or upload it to the configured mirror.
4. Calculate SHA-256 from the final uploaded artefact and verify it after download.
5. Where signing is configured, publish the detached signature and document the public-key fingerprint through a separate trusted channel.
6. Write the manifest with the real release date, version, asset name, URLs, checksum, source reference, and compatibility requirements.
7. Change `status` to `published` only after the artefact and metadata are available and verified.
8. Add real screenshots to `site/static/screenshots/` and register them in `site/gallery/screenshots.json`.

A SHA-256 value is an integrity checksum, not a publisher signature. Do not claim a release is signed unless a working signing and key-distribution process exists.

**Never commit ISO images, package archives, or other large binaries to this Git repository.** Git should contain the catalogue and its history, while release hosting/object storage carries the payloads.
