(function () {
  "use strict";

  // ---------------------------------------------------------------- theme --
  // By default the site follows the system theme. The header button overrides
  // it for the current page only (nothing is stored in the browser).
  var root = document.documentElement;
  var lightMedia = window.matchMedia
    ? window.matchMedia("(prefers-color-scheme: light)")
    : null;
  var themeToggles = document.querySelectorAll("[data-theme-toggle]");

  function effectiveTheme() {
    var forced = root.getAttribute("data-theme");
    if (forced === "light" || forced === "dark") return forced;
    return lightMedia && lightMedia.matches ? "light" : "dark";
  }

  function syncThemeButtons() {
    var next = effectiveTheme() === "dark" ? "light" : "dark";
    var label =
      next === "light" ? "Passer au thème clair" : "Passer au thème sombre";
    themeToggles.forEach(function (button) {
      button.setAttribute("aria-label", label);
      button.setAttribute("title", label);
    });
  }

  themeToggles.forEach(function (button) {
    button.addEventListener("click", function () {
      root.setAttribute(
        "data-theme",
        effectiveTheme() === "dark" ? "light" : "dark"
      );
      syncThemeButtons();
    });
  });
  if (lightMedia) {
    if (lightMedia.addEventListener) {
      lightMedia.addEventListener("change", syncThemeButtons);
    } else if (lightMedia.addListener) {
      lightMedia.addListener(syncThemeButtons);
    }
  }
  syncThemeButtons();

  // ------------------------------------------------------------ copy button --
  var toast = document.getElementById("toast");
  var toastTimer = null;

  function showToast(message) {
    if (!toast) return;
    toast.textContent = message;
    toast.classList.add("show");
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(function () {
      toast.classList.remove("show");
    }, 1800);
  }

  function copyFallback(text) {
    var previous = document.activeElement;
    var area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.top = "0";
    area.style.left = "-9999px";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.focus();
    area.select();
    area.setSelectionRange(0, text.length);
    var copied = false;
    try {
      copied = document.execCommand("copy");
    } catch (error) {
      copied = false;
    }
    document.body.removeChild(area);
    if (previous && typeof previous.focus === "function") {
      previous.focus({ preventScroll: true });
    }
    return copied;
  }

  function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      return navigator.clipboard.writeText(text).catch(function () {
        if (!copyFallback(text)) throw new Error("copy failed");
      });
    }
    if (copyFallback(text)) return Promise.resolve();
    return Promise.reject(new Error("copy failed"));
  }

  document.querySelectorAll("[data-copy]").forEach(function (button) {
    button.addEventListener("click", function () {
      copyText(button.getAttribute("data-copy")).then(
        function () {
          showToast("Commande copiée");
        },
        function () {
          showToast("Copie impossible");
        }
      );
    });
  });

  // ----------------------------------------------------- screenshot tabs --
  var tabs = Array.prototype.slice.call(
    document.querySelectorAll('[role="tab"]')
  );
  if (tabs.length) {
    var panels = tabs.map(function (tab) {
      return document.getElementById(tab.getAttribute("aria-controls"));
    });

    var selectTab = function (index, moveFocus) {
      tabs.forEach(function (tab, i) {
        var selected = i === index;
        tab.setAttribute("aria-selected", selected ? "true" : "false");
        tab.tabIndex = selected ? 0 : -1;
        if (panels[i]) panels[i].hidden = !selected;
      });
      if (moveFocus) tabs[index].focus();
    };

    tabs.forEach(function (tab, i) {
      tab.addEventListener("click", function () {
        selectTab(i, false);
      });
      tab.addEventListener("keydown", function (event) {
        var next = null;
        if (event.key === "ArrowRight" || event.key === "ArrowDown") {
          next = (i + 1) % tabs.length;
        } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
          next = (i - 1 + tabs.length) % tabs.length;
        } else if (event.key === "Home") {
          next = 0;
        } else if (event.key === "End") {
          next = tabs.length - 1;
        }
        if (next !== null) {
          event.preventDefault();
          selectTab(next, true);
        }
      });
    });

    var initial = -1;
    tabs.forEach(function (tab, i) {
      if (tab.getAttribute("aria-selected") === "true") initial = i;
    });
    selectTab(initial < 0 ? 0 : initial, false);
  }

  // ---------------------------------------------------------- downloads --
  var assetLinks = document.querySelectorAll("a[data-asset]");
  if (!assetLinks.length) return;

  var ua = navigator.userAgent || "";
  var arm = /aarch64|arm64|\bARM\b/i.test(ua);
  var arch = arm
    ? "arm64"
    : /WOW64|Win32|i[3-6]86/.test(ua) && !/Win64|x64/.test(ua)
      ? "x86"
      : "x64";
  var os = /Windows/.test(ua)
    ? "windows"
    : /Linux|X11/.test(ua) && !/Android|CrOS/.test(ua)
      ? "linux"
      : "";

  function setupMainButton() {
    var button = document.getElementById("download-main");
    if (!button || !os) return;
    var key = os === "windows" ? "msi-" + arch : "deb-" + arch;
    var link = document.querySelector('a[data-asset="' + key + '"]');
    if (!link) return;
    var label = button.querySelector("[data-main-label]");
    if (label) {
      label.textContent =
        os === "windows"
          ? "Télécharger pour Windows"
          : "Télécharger pour Linux (.deb)";
    }
    button.href = link.href;
  }

  function initDownloads() {
    if (typeof fetch !== "function") {
      setupMainButton();
      return;
    }
    fetch("https://api.github.com/repos/Qoats/ArpWise/releases/latest", {
      headers: { Accept: "application/vnd.github+json" }
    })
      .then(function (response) {
        return response.ok ? response.json() : null;
      })
      .then(function (release) {
        if (!release || !release.assets) return;
        var map = {};
        var arches = {
          amd64: "x64",
          i386: "x86",
          arm64: "arm64",
          x86_64: "x64",
          i686: "x86",
          aarch64: "arm64",
          x64: "x64",
          x86: "x86"
        };
        release.assets.forEach(function (asset) {
          var match;
          if (
            (match = /^ArpWise-.+-windows-(x64|x86|arm64)\.(msi|zip)$/.exec(
              asset.name
            ))
          ) {
            map[match[2] + "-" + match[1]] = asset;
          } else if (
            (match = /^arpwise_.+_(amd64|i386|arm64)\.deb$/.exec(asset.name))
          ) {
            map["deb-" + arches[match[1]]] = asset;
          } else if (
            (match = /^arpwise-.+\.(x86_64|i686|aarch64)\.rpm$/.exec(
              asset.name
            ))
          ) {
            map["rpm-" + arches[match[1]]] = asset;
          }
        });
        document.querySelectorAll("a[data-asset]").forEach(function (element) {
          var asset = map[element.getAttribute("data-asset")];
          if (!asset) return;
          element.href = asset.browser_download_url;
          element.title =
            asset.name + " (" + (asset.size / 1048576).toFixed(1) + " Mo)";
        });
        var version = String(release.tag_name || "").replace(/^v/, "");
        if (version) {
          document.querySelectorAll("[data-version]").forEach(function (element) {
            element.textContent = version;
          });
        }
      })
      .catch(function () {
        /* keep the links already present in the page */
      })
      .then(setupMainButton);
    setupMainButton();
  }

  initDownloads();
})();
