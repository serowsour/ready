use axum::{routing::get, Json, Router};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    net::SocketAddr,
    path::{Path, PathBuf},
};
use tower_http::services::ServeDir;

#[derive(Clone, Debug, Deserialize)]
struct SiteConfig {
    schema_version: u32,
    site_name: String,
    listen_address: String,
    repositories: RepositoryLinks,
    mirror: MirrorConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct RepositoryLinks {
    readyos: String,
    ready_website: String,
    ready_updates: String,
    ready_apps: String,
    ready_releases: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct MirrorConfig {
    label: String,
    base_url: Option<String>,
    path_template: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct IsoAsset {
    filename: String,
    #[serde(default)]
    sha256: Option<String>,
    #[serde(default)]
    size_bytes: Option<u64>,
    #[serde(default)]
    github_asset_url: Option<String>,
    #[serde(default)]
    mirror_url: Option<String>,
    #[serde(default)]
    signature_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OsRelease {
    schema_version: u32,
    version: String,
    channel: String,
    status: String,
    #[serde(default)]
    release_date: Option<String>,
    summary: String,
    #[serde(default)]
    release_tag: Option<String>,
    #[serde(default)]
    release_page_url: Option<String>,
    #[serde(default)]
    iso: Option<IsoAsset>,
    #[serde(default)]
    minimum_readyupdates_version: Option<String>,
    #[serde(default)]
    minimum_ready_apps_version: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct OsUpdate {
    schema_version: u32,
    from_version: String,
    version: String,
    status: String,
    #[serde(default)]
    release_date: Option<String>,
    summary: String,
    #[serde(default)]
    minimum_os_version: Option<String>,
    #[serde(default)]
    package_manifest_url: Option<String>,
    #[serde(default)]
    signature_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AppRelease {
    schema_version: u32,
    app_id: String,
    name: String,
    version: String,
    status: String,
    summary: String,
    minimum_os_version: String,
    #[serde(default)]
    minimum_app_api_version: Option<String>,
    #[serde(default)]
    source_repository: Option<String>,
    #[serde(default)]
    package_url: Option<String>,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Screenshot {
    title: String,
    caption: String,
    version: String,
    image_path: String,
    alt: String,
}

#[derive(Clone, Debug, Serialize)]
struct PublicCatalog {
    site_name: String,
    repositories: RepositoryLinks,
    mirror: MirrorConfig,
    latest_release: Option<OsRelease>,
    os_releases: Vec<OsRelease>,
    updates: Vec<OsUpdate>,
    apps: Vec<AppRelease>,
    screenshots: Vec<Screenshot>,
}

#[derive(Deserialize)]
struct GalleryFile {
    schema_version: u32,
    #[serde(default)]
    screenshots: Vec<Screenshot>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let site_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let config_path = env::var_os("READY_SITE_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| site_root.join("config").join("site.json"));

    let config: SiteConfig = serde_json::from_slice(&fs::read(config_path)?)?;
    validate_config(&config)?;
    let address: SocketAddr = config.listen_address.parse()?;

    let app = Router::new()
        .route("/api/catalog.json", get(public_catalog))
        .fallback_service(ServeDir::new(site_root.join("static")).append_index_html_on_directories(true))
        .with_state(AppState { site_root, config });

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("{} website listening on http://{address}", "Ready OS");
    axum::serve(listener, app).await?;
    Ok(())
}

#[derive(Clone)]
struct AppState {
    site_root: PathBuf,
    config: SiteConfig,
}

async fn public_catalog(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Json<PublicCatalog> {
    Json(load_catalog(&state.site_root, &state.config))
}

fn validate_config(config: &SiteConfig) -> Result<(), Box<dyn std::error::Error>> {
    if config.schema_version != 1 {
        return Err(format!("Unsupported site config schema: {}", config.schema_version).into());
    }
    for (name, value) in [
        ("readyos", config.repositories.readyos.as_str()),
        ("ready_website", config.repositories.ready_website.as_str()),
        ("ready_updates", config.repositories.ready_updates.as_str()),
        ("ready_apps", config.repositories.ready_apps.as_str()),
        ("ready_releases", config.repositories.ready_releases.as_str()),
    ] {
        if !is_http_url(value) {
            return Err(format!("Config value '{name}' must be an HTTP(S) URL").into());
        }
    }
    if let Some(base) = &config.mirror.base_url {
        if !base.trim().is_empty() && !is_http_url(base) {
            return Err("mirror.base_url must be an HTTP(S) URL or null".into());
        }
    }
    Ok(())
}

fn is_http_url(value: &str) -> bool {
    let value = value.trim().to_ascii_lowercase();
    value.starts_with("https://") || value.starts_with("http://")
}

fn load_catalog(site_root: &Path, config: &SiteConfig) -> PublicCatalog {
    let os_root = site_root.join("releases").join("os");
    let mut releases = Vec::new();
    let mut updates = Vec::new();

    for release_dir in child_directories(&os_root) {
        let Some(release) = read_json::<OsRelease>(&release_dir.join("release.json")) else {
            continue;
        };
        if release.schema_version != 1 || !folder_matches_version(&release_dir, &release.version) {
            eprintln!("Skipping invalid OS release manifest: {}", release_dir.display());
            continue;
        }

        updates.extend(read_updates(&release_dir, &release.version));
        releases.push(release);
    }

    releases.sort_by(|left, right| parse_version(&left.version).cmp(&parse_version(&right.version)));
    updates.sort_by(|left, right| parse_version(&left.version).cmp(&parse_version(&right.version)));

    let latest_release = releases
        .iter()
        .filter(|release| release.status == "published")
        .max_by(|left, right| parse_version(&left.version).cmp(&parse_version(&right.version)))
        .cloned();

    let apps = read_latest_apps(&site_root.join("releases").join("apps"));
    let screenshots = read_gallery(&site_root.join("gallery").join("screenshots.json"));

    PublicCatalog {
        site_name: config.site_name.clone(),
        repositories: config.repositories.clone(),
        mirror: config.mirror.clone(),
        latest_release,
        os_releases: releases,
        updates,
        apps,
        screenshots,
    }
}

fn read_updates(release_dir: &Path, parent_version: &str) -> Vec<OsUpdate> {
    let mut found = Vec::new();
    for update_dir in child_directories(&release_dir.join("updates")) {
        let Some(update) = read_json::<OsUpdate>(&update_dir.join("update.json")) else {
            continue;
        };
        let valid = update.schema_version == 1
            && update.status == "published"
            && update.from_version == parent_version
            && folder_matches_version(&update_dir, &update.version)
            && parse_version(&update.version) > parse_version(parent_version);
        if valid {
            found.push(update);
        }
    }
    found
}

fn read_latest_apps(apps_root: &Path) -> Vec<AppRelease> {
    let mut latest: BTreeMap<String, AppRelease> = BTreeMap::new();
    for app_dir in child_directories(apps_root) {
        for version_dir in child_directories(&app_dir) {
            let Some(app) = read_json::<AppRelease>(&version_dir.join("app.json")) else {
                continue;
            };
            let valid = app.schema_version == 1
                && app.status == "published"
                && folder_matches_version(&version_dir, &app.version)
                && Version::parse(&app.minimum_os_version).is_ok();
            if !valid {
                continue;
            }

            match latest.get(&app.app_id) {
                Some(current) if parse_version(&current.version) >= parse_version(&app.version) => {}
                _ => {
                    latest.insert(app.app_id.clone(), app);
                }
            }
        }
    }

    let mut apps: Vec<_> = latest.into_values().collect();
    apps.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    apps
}

fn read_gallery(path: &Path) -> Vec<Screenshot> {
    match read_json::<GalleryFile>(path) {
        Some(file) if file.schema_version == 1 => {
            file.screenshots.into_iter().filter(valid_screenshot).collect()
        }
        Some(_) => {
            eprintln!("Unsupported screenshot gallery schema: {}", path.display());
            Vec::new()
        }
        None => Vec::new(),
    }
}

fn valid_screenshot(image: &Screenshot) -> bool {
    image.image_path.starts_with("/screenshots/")
        && !image.image_path.contains("..")
        && image.title.len() <= 120
        && image.alt.len() <= 240
}

fn child_directories(path: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut directories: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    directories.sort();
    directories
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("Could not read {}: {error}", path.display());
            return None;
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(value) => Some(value),
        Err(error) => {
            eprintln!("Invalid JSON in {}: {error}", path.display());
            None
        }
    }
}

fn folder_matches_version(folder: &Path, version: &str) -> bool {
    let Some(name) = folder.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    name.strip_prefix('v').unwrap_or(name) == version && Version::parse(version).is_ok()
}

fn parse_version(value: &str) -> Version {
    Version::parse(value).unwrap_or_else(|_| Version::new(0, 0, 0))
}

#[cfg(test)]
mod tests {
    use super::{folder_matches_version, parse_version};
    use std::path::Path;

    #[test]
    fn semantic_versions_are_sorted_numerically() {
        assert!(parse_version("0.10.0") > parse_version("0.2.0"));
        assert!(parse_version("0.2.0") > parse_version("0.1.9"));
        assert!(parse_version("0.2.1") > parse_version("0.2.0"));
    }

    #[test]
    fn folder_name_must_match_manifest_version() {
        assert!(folder_matches_version(Path::new("v0.2.0"), "0.2.0"));
        assert!(!folder_matches_version(Path::new("v0.1.0"), "0.2.0"));
        assert!(!folder_matches_version(Path::new("invalid"), "invalid"));
    }
}
