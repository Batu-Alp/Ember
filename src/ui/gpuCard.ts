// GPU card: load, temperature, VRAM. Shows the backend's reason when the GPU is N/A.
import type { SensorStatus, Snapshot } from "../types";
import { $, fmtMem, fmtPct, loadLevel, loadWord, setLevelClass, setText, setWidth, tempLevel } from "./format";

export function renderGpuCard(s: Snapshot, status: SensorStatus | null): void {
  const g = s.gpu;
  const hint = $("gpu-hint");
  const badge = $("gpu-level");

  if (!g) {
    setText($("gpu-name"), "");
    showNa($("gpu-usage"));
    $("gpu-unit").hidden = true;
    setWidth($("gpu-bar"), 0);
    showNa($("gpu-temp"));
    showNa($("gpu-vram"));
    setWidth($("vram-bar"), 0);
    setText(badge, "N/A");
    setLevelClass(badge, null);
    setText(hint, status?.gpu ?? "GPU data is not available.");
    hint.hidden = false;
    return;
  }

  setText($("gpu-name"), g.name);

  if (g.poweredOn === false) {
    const usage = $("gpu-usage");
    setText(usage, "Off");
    usage.classList.add("na");
    $("gpu-unit").hidden = true;
    setWidth($("gpu-bar"), 0);
    showNa($("gpu-temp"));
    showNa($("gpu-vram"));
    setWidth($("vram-bar"), 0);
    setText(badge, "Power saving");
    setLevelClass(badge, "ok");
    setText(
      hint,
      "Windows has switched the NVIDIA GPU off because nothing needs it. It is idle and not producing heat. " +
      "It turns on by itself when a game or 3D app starts.",
    );
    hint.hidden = false;
    return;
  }
  hint.hidden = true;

  const usage = $("gpu-usage");
  const bar = $("gpu-bar");
  if (g.usagePct === null) {
    showNa(usage);
    $("gpu-unit").hidden = true;
    setWidth(bar, 0);
    setText(badge, "N/A");
    setLevelClass(badge, null);
  } else {
    setText(usage, fmtPct(g.usagePct));
    usage.classList.remove("na");
    $("gpu-unit").hidden = false;
    const lvl = loadLevel(g.usagePct);
    setWidth(bar, g.usagePct);
    setLevelClass(bar, lvl === "ok" ? null : lvl);
    setText(badge, loadWord(g.usagePct));
    setLevelClass(badge, lvl);
  }

  const temp = $("gpu-temp");
  if (g.tempC === null) {
    showNa(temp);
  } else {
    setText(temp, `${g.tempC.toFixed(0)} °C`);
    temp.classList.remove("na");
    setLevelClass(temp, tempLevel(g.tempC, "gpu"));
  }

  const vram = $("gpu-vram");
  const vramBar = $("vram-bar");
  if (g.vramUsedMb === null || g.vramTotalMb === null) {
    showNa(vram);
    setWidth(vramBar, 0);
  } else {
    setText(vram, `${fmtMem(g.vramUsedMb)} / ${fmtMem(g.vramTotalMb)}`);
    vram.classList.remove("na");
    const pct = g.vramTotalMb > 0 ? (g.vramUsedMb / g.vramTotalMb) * 100 : 0;
    setWidth(vramBar, pct);
    const lvl = loadLevel(pct);
    setLevelClass(vramBar, lvl === "ok" ? null : lvl);
  }
}

function showNa(el: HTMLElement): void {
  setText(el, "N/A");
  el.classList.add("na");
  setLevelClass(el, null);
}
