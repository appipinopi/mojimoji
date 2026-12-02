(() => {
  let wasmReady = null;
  let formatCountFn = null;
  let hideTimer = null;
  let enabled = true;
  let profilesCsv = "default";

  chrome.storage.local.get({ enabled: true, profiles: ["default"] }, (res) => {
    enabled = res.enabled;
    profilesCsv = Array.isArray(res.profiles) && res.profiles.length > 0
      ? res.profiles.join(",")
      : "default";
  });

  chrome.storage.onChanged.addListener((changes) => {
    if (changes.enabled) enabled = changes.enabled.newValue;
    if (changes.profiles) {
      const p = changes.profiles.newValue;
      profilesCsv = Array.isArray(p) && p.length > 0 ? p.join(",") : "default";
    }
  });

  async function ensureWasm() {
    if (formatCountFn) return formatCountFn;
    if (!wasmReady) {
      wasmReady = (async () => {
        const jsUrl = chrome.runtime.getURL("pkg/mojimoji_wasm.js");
        const wasmUrl = chrome.runtime.getURL("pkg/mojimoji_wasm_bg.wasm");
        const mod = await import(jsUrl);
        await mod.default(wasmUrl);
        formatCountFn = mod.format_count;
        return formatCountFn;
      })();
    }
    return wasmReady;
  }

  function getOrCreateTooltip() {
    let el = document.getElementById("mojimoji-wasm-tooltip");
    if (!el) {
      el = document.createElement("div");
      el.id = "mojimoji-wasm-tooltip";
      Object.assign(el.style, {
        position: "fixed",
        display: "none",
        pointerEvents: "none",
        zIndex: "2147483647",
        background: "rgba(32, 32, 36, 0.94)",
        color: "#ffffff",
        padding: "6px 12px",
        borderRadius: "8px",
        fontSize: "13px",
        fontFamily: '"Yu Gothic UI", system-ui, sans-serif',
        fontWeight: "500",
        boxShadow: "0 8px 24px rgba(0, 0, 0, 0.4)",
        border: "1px solid rgba(255, 255, 255, 0.14)",
      });
      document.documentElement.appendChild(el);
    }
    return el;
  }

  function hideTooltip() {
    if (hideTimer) {
      clearTimeout(hideTimer);
      hideTimer = null;
    }
    const el = document.getElementById("mojimoji-wasm-tooltip");
    if (el) el.style.display = "none";
  }

  document.addEventListener("mouseup", async (e) => {
    if (!enabled) return;
    const sel = window.getSelection();
    const text = sel ? sel.toString() : "";
    if (!text) {
      hideTooltip();
      return;
    }
    try {
      const fn = await ensureWasm();
      const label = fn(text, profilesCsv);
      if (!label) {
        hideTooltip();
        return;
      }
      const el = getOrCreateTooltip();
      el.textContent = label;
      el.style.left = `${Math.min(e.clientX + 14, window.innerWidth - 160)}px`;
      el.style.top = `${Math.min(e.clientY + 14, window.innerHeight - 40)}px`;
      el.style.display = "block";
      if (hideTimer) clearTimeout(hideTimer);
      hideTimer = setTimeout(hideTooltip, 3000);
    } catch (_) {
      // WASM 未ビルド環境などでは静かに無視
    }
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") hideTooltip();
  });
})();
