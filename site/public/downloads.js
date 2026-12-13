const RELEASE_API = "https://api.github.com/repos/Shootmewolft/iris/releases/latest";

const PLATFORM = {
  WINDOWS: "windows",
  MACOS: "macos",
  LINUX: "linux",
};

const PRIMARY_LABEL = {
  [PLATFORM.WINDOWS]: "Descargar para Windows",
  [PLATFORM.MACOS]: "Descargar para macOS",
  [PLATFORM.LINUX]: "Descargar para Linux",
};

const SECONDARY_LABEL = {
  [PLATFORM.WINDOWS]: "Windows",
  [PLATFORM.MACOS]: "macOS",
  [PLATFORM.LINUX]: "Linux",
};

const ASSET_PREFERENCE = {
  [PLATFORM.WINDOWS]: [/x64-setup\.exe$/i, /\.msi$/i],
  [PLATFORM.MACOS]: [/aarch64\.dmg$/i, /\.dmg$/i],
  [PLATFORM.LINUX]: [/\.AppImage$/i, /\.deb$/i, /\.rpm$/i],
};

const BUTTON_CLASS = {
  PRIMARY: "button-primary",
  SECONDARY: "button-secondary",
};

function detectPlatform() {
  const hint = (navigator.userAgentData?.platform || navigator.platform || navigator.userAgent || "").toLowerCase();
  if (hint.includes("mac")) {
    return PLATFORM.MACOS;
  }
  if (hint.includes("linux") || hint.includes("x11")) {
    return PLATFORM.LINUX;
  }
  return PLATFORM.WINDOWS;
}

function pickAsset(assets, platform) {
  for (const pattern of ASSET_PREFERENCE[platform]) {
    const asset = assets.find((candidate) => pattern.test(candidate.name));
    if (asset) {
      return asset;
    }
  }
  return undefined;
}

function highlight(container, platform) {
  const buttons = [...container.querySelectorAll("[data-platform]")];
  const primary = buttons.find((button) => button.dataset.platform === platform);
  if (!primary) {
    return;
  }
  for (const button of buttons) {
    const isPrimary = button === primary;
    button.classList.toggle(BUTTON_CLASS.PRIMARY, isPrimary);
    button.classList.toggle(BUTTON_CLASS.SECONDARY, !isPrimary);
    button.textContent = isPrimary ? PRIMARY_LABEL[button.dataset.platform] : SECONDARY_LABEL[button.dataset.platform];
  }
  container.prepend(primary);
}

async function linkLatestRelease(container, note) {
  const response = await fetch(RELEASE_API, { headers: { Accept: "application/vnd.github+json" } });
  if (!response.ok) {
    return;
  }
  const release = await response.json();
  for (const button of container.querySelectorAll("[data-platform]")) {
    const asset = pickAsset(release.assets ?? [], button.dataset.platform);
    if (asset) {
      button.href = asset.browser_download_url;
    }
  }
  if (note && release.tag_name) {
    note.firstChild.textContent = `Se actualiza sola. Versión ${release.tag_name.replace(/^v/, "")}. `;
  }
}

document.addEventListener("DOMContentLoaded", () => {
  const container = document.querySelector("[data-downloads]");
  if (!container) {
    return;
  }
  highlight(container, detectPlatform());
  linkLatestRelease(container, document.querySelector("[data-release-note]")).catch(() => undefined);
});
