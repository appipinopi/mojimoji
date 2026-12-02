const enabledEl = document.getElementById("enabled");
const profEls = Array.from(document.querySelectorAll(".prof"));

chrome.storage.local.get({ enabled: true, profiles: ["default"] }, (res) => {
  enabledEl.checked = res.enabled;
  const set = new Set(res.profiles);
  profEls.forEach((el) => {
    el.checked = set.has(el.value);
  });
});

enabledEl.addEventListener("change", () => {
  chrome.storage.local.set({ enabled: enabledEl.checked });
});

profEls.forEach((el) => {
  el.addEventListener("change", () => {
    const selected = profEls.filter((p) => p.checked).map((p) => p.value);
    chrome.storage.local.set({
      profiles: selected.length > 0 ? selected : ["default"],
    });
  });
});
