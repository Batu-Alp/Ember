// Small shared helpers for the UI.

export function $(id: string): HTMLElement {
  const el = document.getElementById(id);
  if (!el) throw new Error(`#${id} missing in index.html`);
  return el;
}

export type Level = "ok" | "warn" | "hot";

/** Colour band for a 0..100 load value. */
export function loadLevel(pct: number): Level {
  if (pct >= 80) return "hot";
  if (pct >= 50) return "warn";
  return "ok";
}

/** Plain-language word for the whole-machine CPU load. */
export function loadWord(pct: number): string {
  if (pct >= 85) return "Very busy";
  if (pct >= 60) return "Busy";
  if (pct >= 25) return "Moderate";
  return "Light";
}

/**
 * Colour band for a temperature. Hot = the default alert thresholds (CPU 90 °C, GPU 85 °C);
 * warn = 10 °C below. Phase 5 will read the thresholds from the config.
 */
export function tempLevel(c: number, kind: "cpu" | "gpu"): Level {
  const hot = kind === "cpu" ? 90 : 85;
  if (c >= hot) return "hot";
  if (c >= hot - 10) return "warn";
  return "ok";
}

/** "NVIDIA GeForce GTX 1050" → "NVIDIA", "Intel(R) UHD Graphics 630" → "Intel". */
export function adapterShort(name: string | null): string {
  if (!name) return "";
  return name.split(/[\s(]/)[0];
}

/** Writes only when the value changed, so WebView2 doesn't re-lay-out unchanged text. */
export function setText(el: HTMLElement, text: string): void {
  if (el.textContent !== text) el.textContent = text;
}

/** Sets a bar's width (0..100 %) only when it changed. */
export function setWidth(el: HTMLElement, pct: number): void {
  // Compare against our own cache: the browser normalizes style.width ("12.0%" → "12%").
  const w = `${Math.max(0, Math.min(pct, 100)).toFixed(1)}%`;
  if (el.dataset.w !== w) {
    el.dataset.w = w;
    el.style.width = w;
  }
}

/** Sets the ok/warn/hot class; touches the DOM only when it changes. */
export function setLevelClass(el: Element, level: Level | null): void {
  for (const l of ["ok", "warn", "hot"] as const) {
    const want = l === level;
    if (el.classList.contains(l) !== want) el.classList.toggle(l, want);
  }
}

export function fmtPct(v: number): string {
  return v >= 10 ? v.toFixed(0) : v.toFixed(1);
}

export function fmtMem(mb: number): string {
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${mb} MB`;
}

/** `chrome.exe` → `chrome` for friendlier display. */
export function appName(exe: string): string {
  return exe.replace(/\.exe$/i, "");
}
