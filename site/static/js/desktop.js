(() => {
  "use strict";

  const byId = (id) => document.getElementById(id);
  const clock = byId("desktop-clock");

  function updateClock() {
    if (!clock) return;
    const now = new Date();
    clock.dateTime = now.toISOString();
    clock.textContent = new Intl.DateTimeFormat(undefined, {
      hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23"
    }).format(now);
    clock.title = new Intl.DateTimeFormat(undefined, { dateStyle: "full" }).format(now);
  }

  function node(tag, className, value) {
    const element = document.createElement(tag);
    if (className) element.className = className;
    if (value !== undefined) element.textContent = value;
    return element;
  }

  function validHttpUrl(value) {
    try {
      const url = new URL(value);
      return url.protocol === "https:" || url.protocol === "http:";
    } catch {
      return false;
    }
  }

  function externalLink(label, url, className = "button secondary") {
    if (!validHttpUrl(url)) return null;
    const link = node("a", className, label);
    link.href = url;
    link.target = "_blank";
    link.rel = "noopener noreferrer";
    return link;
  }

  function renderEmpty(container, label, title, description, href, linkLabel) {
    container.replaceChildren();
    const card = node("div", "empty-card");
    card.append(node("span", "empty-icon", "·"));
    card.append(node("small", "", label));
    card.append(node("h3", "", title));
    card.append(node("p", "", description));
    const link = externalLink(linkLabel, href);
    if (link) card.append(link);
    container.append(card);
  }

  function mirrorUrl(release, config) {
    const iso = release.iso;
    if (!iso) return "";
    if (validHttpUrl(iso.mirror_url || "")) return iso.mirror_url;
    if (!validHttpUrl(config.mirror.base_url || "")) return "";
    if (!iso.filename || iso.filename.includes("/") || iso.filename.includes("\\")) return "";
    const path = String(config.mirror.path_template || "")
      .replaceAll("{version}", release.version)
      .replaceAll("{filename}", encodeURIComponent(iso.filename));
    if (!path || path.includes("..") || path.startsWith("/")) return "";
    return config.mirror.base_url.replace(/\/$/, "") + "/" + path;
  }

  function githubAssetUrl(release) {
    const assetUrl = release.iso && release.iso.github_asset_url;
    return validHttpUrl(assetUrl || "") ? assetUrl : "";
  }

  function renderDownloads(data) {
    const root = byId("release-content");
    const release = data.latest_release;
    const status = byId("release-status");
    if (!release) {
      status.textContent = "No public release available yet";
      renderEmpty(root, "NO PUBLIC BUILD YET",
        "The download shelf is being prepared.",
        "There is no published Ready OS ISO in the release catalogue yet. Placeholder manifests are never displayed as real downloads.",
        data.repositories.ready_releases, "Check GitHub Releases ↗");
      return;
    }

    status.textContent = "Latest published version: " + release.version;
    root.replaceChildren();
    const card = node("article", "release-card");
    const top = node("div", "release-top");
    top.append(node("span", "release-badge", "LATEST PUBLISHED"));
    top.append(node("span", "release-channel", release.channel || "release"));
    card.append(top);

    const heading = node("h3", "release-version", "Ready OS " + release.version);
    card.append(heading);
    card.append(node("p", "release-date", "Published: " + (release.release_date || "Date not published")));
    card.append(node("p", "release-summary", release.summary || "No release summary supplied."));

    const actions = node("div", "release-actions");
    const githubUrl = githubAssetUrl(release);
    const mirror = mirrorUrl(release, data);
    const github = externalLink("Download from GitHub ↓", githubUrl, "button primary");
    const mirrorLink = externalLink("Download from " + data.mirror.label + " ↓", mirror);
    const releasePage = release.release_page_url && validHttpUrl(release.release_page_url)
      ? release.release_page_url
      : data.repositories.ready_releases;
    const notes = externalLink("Release notes ↗", releasePage, "text-link");
    if (github) actions.append(github);
    if (mirrorLink) actions.append(mirrorLink);
    if (notes) actions.append(notes);
    card.append(actions);

    const checksum = release.iso && release.iso.sha256;
    if (checksum && /^[a-fA-F0-9]{64}$/.test(checksum)) {
      const check = node("div", "checksum");
      check.append(node("small", "", "SHA-256"));
      check.append(node("code", "", checksum));
      card.append(check);
    }
    if (!github && !mirrorLink) {
      const warning = node("p", "inline-warning",
        "This release is listed, but no valid download URL is configured yet. Downloads are disabled until its assets are published.");
      card.append(warning);
    }
    root.append(card);

    const screenshots = (data.screenshots || []).filter(image =>
      image.version === release.version &&
      image.image_path &&
      image.image_path.startsWith("/screenshots/") &&
      !image.image_path.includes("..")
    );
    if (screenshots.length) {
      const screenshotSection = node("section", "release-screenshots");
      screenshotSection.append(node("h3", "", "Screenshots for " + release.version));
      const screenshotGrid = node("div", "release-screenshot-grid");
      screenshots.forEach(image => {
        const figure = node("figure", "release-screenshot");
        const img = document.createElement("img");
        img.src = image.image_path;
        img.alt = image.alt || image.title || "Ready OS screenshot";
        img.loading = "lazy";
        figure.append(img);
        const caption = node("figcaption", "", image.title + " — " + image.caption);
        figure.append(caption);
        screenshotGrid.append(figure);
      });
      screenshotSection.append(screenshotGrid);
      root.append(screenshotSection);
    }

    const history = node("section", "release-history");
    history.append(node("h3", "", "Release and update history"));
    const publishedReleases = (data.os_releases || [])
      .filter(item => item.status === "published");
    if (!publishedReleases.length) {
      history.append(node("p", "empty-note", "No published OS releases are listed."));
    } else {
      publishedReleases.forEach(item => {
        const group = node("article", "release-history-group");
        const heading = node("div", "release-history-heading");
        heading.append(node("strong", "", "Ready OS " + item.version));
        heading.append(node("small", "", item.release_date || "Date not published"));
        group.append(heading);
        group.append(node("p", "", item.summary || "No release summary supplied."));
        const updates = (data.updates || []).filter(update => update.from_version === item.version);
        updates.forEach(update => {
          const row = node("div", "update-row");
          row.append(node("strong", "", update.from_version + "  →  " + update.version));
          row.append(node("time", "", update.release_date || "Date not published"));
          row.append(node("p", "", update.summary));
          group.append(row);
        });
        history.append(group);
      });
    }
    root.append(history);
  }

  function renderApps(data) {
    const root = byId("apps-content");
    root.replaceChildren();
    if (!data.apps || !data.apps.length) {
      renderEmpty(root, "CATALOGUE NOT PUBLISHED",
        "The app shelf is still being stocked.",
        "There are no published app manifests yet. Planned applications are not shown as downloadable software.",
        data.repositories.ready_apps, "Open the Ready apps repository ↗");
      return;
    }
    data.apps.forEach(app => {
      const card = node("article", "app-card");
      card.append(node("div", "app-mark", "R"));
      card.append(node("small", "app-version", "v" + app.version));
      card.append(node("h3", "", app.name));
      card.append(node("p", "", app.summary));
      const minimum = node("div", "minimum-version");
      minimum.append(node("small", "", "MINIMUM OS"));
      minimum.append(node("strong", "", app.minimum_os_version));
      card.append(minimum);

      const appUpdates = (data.app_updates || []).filter(update => update.app_id === app.app_id);
      if (appUpdates.length) {
        const history = node("div", "app-update-history");
        history.append(node("small", "", "PUBLISHED UPDATES"));
        appUpdates.forEach(update => {
          const line = node("div", "app-update-line");
          line.append(node("strong", "", update.from_version + " → " + update.version));
          if (update.release_date) line.append(node("time", "", update.release_date));
          history.append(line);
        });
        card.append(history);
      }

      const source = externalLink("Source & release ↗",
        validHttpUrl(app.source_repository || "") ? app.source_repository : data.repositories.ready_apps,
        "app-source");
      if (source) card.append(source);
      root.append(card);
    });
  }

  function renderGallery(data) {
    const root = byId("gallery-content");
    root.replaceChildren();
    if (!data.screenshots || !data.screenshots.length) {
      renderEmpty(root, "GALLERY IN PROGRESS",
        "No screenshots have been published yet.",
        "Add genuine screenshots under site/static/screenshots/ and register them in site/gallery/screenshots.json.",
        data.repositories.ready_website, "Open the website repository ↗");
      return;
    }
    data.screenshots.forEach(image => {
      if (!image.image_path || !image.image_path.startsWith("/screenshots/") ||
          image.image_path.includes("..")) return;
      const figure = node("figure", "gallery-card");
      const img = document.createElement("img");
      img.src = image.image_path;
      img.alt = image.alt || image.title || "Ready OS screenshot";
      img.loading = "lazy";
      figure.append(img);
      const caption = node("figcaption", "");
      caption.append(node("strong", "", image.title));
      caption.append(node("span", "", image.caption));
      caption.append(node("small", "", image.version));
      figure.append(caption);
      root.append(figure);
    });
    if (!root.children.length) {
      renderEmpty(root, "GALLERY IN PROGRESS", "No valid screenshots found.",
        "Check the paths in site/gallery/screenshots.json.", data.repositories.ready_website,
        "Open the website repository ↗");
    }
  }

  function markActiveNavigation() {
    const links = Array.from(document.querySelectorAll(".dock-item[href^='#']"));
    const sections = links.map(link => document.querySelector(link.getAttribute("href"))).filter(Boolean);
    if (!("IntersectionObserver" in window)) return;
    const observer = new IntersectionObserver(entries => {
      entries.forEach(entry => {
        if (!entry.isIntersecting) return;
        links.forEach(link => {
          const active = link.getAttribute("href") === "#" + entry.target.id;
          link.classList.toggle("active", active);
          if (active) link.setAttribute("aria-current", "page");
          else link.removeAttribute("aria-current");
        });
      });
    }, { rootMargin: "-25% 0px -60% 0px" });
    sections.forEach(section => observer.observe(section));
  }

  async function loadCatalogue() {
    try {
      const response = await fetch("/api/catalog.json", { cache: "no-store" });
      if (!response.ok) throw new Error("Catalogue request failed: " + response.status);
      const data = await response.json();
      renderDownloads(data);
      renderApps(data);
      renderGallery(data);
    } catch (error) {
      console.error("Could not load the Ready OS release catalogue:", error);
      const status = byId("release-status");
      if (status) status.textContent = "Catalogue temporarily unavailable";
    }
  }

  updateClock();
  window.setInterval(updateClock, 1000);
  markActiveNavigation();
  loadCatalogue();
})();
