// CPU card: big load number, bar, temperature, per-thread mini bars.
import type { Snapshot } from "../types";
import { $, fmtPct, loadLevel, loadWord, setLevelClass } from "./format";

let coreFills: HTMLElement[] = [];
let coreLabels: HTMLElement[] = [];

export function renderCpuCard(s: Snapshot): void {
  const pct = s.cpu.usagePct;
  const level = loadLevel(pct);

  $("cpu-usage").textContent = fmtPct(pct);
  const bar = $("cpu-bar");
  bar.style.width = `${Math.min(pct, 100)}%`;
  setLevelClass(bar, level === "ok" ? null : level);

  const badge = $("cpu-level");
  badge.textContent = loadWord(pct);
  setLevelClass(badge, level);

  const temp = $("cpu-temp");
  const hint = $("cpu-temp-hint");
  if (s.cpu.tempC === null) {
    temp.textContent = "N/A";
    temp.classList.add("na");
    hint.hidden = false;
  } else {
    temp.textContent = `${s.cpu.tempC.toFixed(0)} °C`;
    temp.classList.remove("na");
    hint.hidden = true;
  }

  renderCores(s.cpu.perCorePct);
}

function renderCores(values: number[]): void {
  if (coreFills.length !== values.length) buildCores(values.length);
  values.forEach((v, i) => {
    coreFills[i].style.height = `${Math.min(v, 100)}%`;
    const lvl = loadLevel(v);
    setLevelClass(coreFills[i], lvl === "ok" ? null : lvl);
    coreLabels[i].textContent = `${v.toFixed(0)}%`;
    coreLabels[i].parentElement!.title = `Thread ${i}: ${v.toFixed(1)} %`;
  });
}

function buildCores(n: number): void {
  const host = $("cores");
  host.replaceChildren();
  coreFills = [];
  coreLabels = [];
  for (let i = 0; i < n; i++) {
    const core = document.createElement("div");
    core.className = "core";
    const col = document.createElement("div");
    col.className = "core-col";
    const fill = document.createElement("div");
    fill.className = "fill";
    col.append(fill);
    const label = document.createElement("span");
    label.className = "core-label";
    core.append(col, label);
    host.append(core);
    coreFills.push(fill);
    coreLabels.push(label);
  }
}
