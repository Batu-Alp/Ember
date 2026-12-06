// CPU card: big load number, bar, temperature, per-thread mini bars.
import type { SensorStatus, Snapshot } from "../types";
import { $, fmtPct, loadLevel, loadWord, setLevelClass, setText, setWidth, tempLevel } from "./format";

let coreFills: HTMLElement[] = [];
let coreLabels: HTMLElement[] = [];

export function renderCpuCard(s: Snapshot, status: SensorStatus | null): void {
  const pct = s.cpu.usagePct;
  const level = loadLevel(pct);

  setText($("cpu-usage"), fmtPct(pct));
  const bar = $("cpu-bar");
  setWidth(bar, pct);
  setLevelClass(bar, level === "ok" ? null : level);

  const badge = $("cpu-level");
  setText(badge, loadWord(pct));
  setLevelClass(badge, level);

  const temp = $("cpu-temp");
  const hint = $("cpu-temp-hint");
  if (s.cpu.tempC === null) {
    setText(temp, "N/A");
    temp.classList.add("na");
    setLevelClass(temp, null);
    setText(hint, status?.cpuTemp ?? "CPU temperature is not available.");
    hint.hidden = false;
  } else {
    setText(temp, `${s.cpu.tempC.toFixed(0)} °C`);
    temp.classList.remove("na");
    setLevelClass(temp, tempLevel(s.cpu.tempC, "cpu"));
    hint.hidden = true;
  }

  renderCores(s.cpu.perCorePct);
}

function renderCores(values: number[]): void {
  if (coreFills.length !== values.length) buildCores(values.length);
  values.forEach((v, i) => {
    const h = `${Math.min(v, 100).toFixed(0)}%`;
    if (coreFills[i].style.height !== h) coreFills[i].style.height = h;
    const lvl = loadLevel(v);
    setLevelClass(coreFills[i], lvl === "ok" ? null : lvl);
    setText(coreLabels[i], `${v.toFixed(0)}%`);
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
    core.title = `Thread ${i}`;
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
