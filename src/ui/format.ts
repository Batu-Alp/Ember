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

export function setLevelClass(el: Element, level: Level | null): void {
  el.classList.remove("ok", "warn", "hot");
  if (level) el.classList.add(level);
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
