// One-sentence answer to "why is my laptop busy right now?".
import type { Snapshot } from "../types";
import { $, appName, fmtPct, loadLevel, loadWord, setLevelClass, setText, tempLevel, type Level } from "./format";

/** Below this, no single app is worth calling out. */
const NOTEWORTHY_CPU = 2;
const NOTEWORTHY_GPU = 5;

const rank: Record<Level, number> = { ok: 0, warn: 1, hot: 2 };

export function renderSummary(s: Snapshot): void {
  const cpu = s.cpu.usagePct;
  const parts: string[] = [];
  let level: Level = loadLevel(cpu);

  let title = `CPU load is ${loadWord(cpu).toLowerCase()} (${fmtPct(cpu)} %)`;
  const g = s.gpu;
  if (g && g.poweredOn === false) {
    title += ", the NVIDIA GPU is off (power saving)";
  } else if (g && g.usagePct !== null) {
    title += `, GPU load is ${loadWord(g.usagePct).toLowerCase()} (${fmtPct(g.usagePct)} %)`;
    level = worse(level, loadLevel(g.usagePct));
  }
  if (g && g.tempC !== null) {
    title += ` at ${g.tempC.toFixed(0)} °C`;
    level = worse(level, tempLevel(g.tempC, "gpu"));
  }
  setText($("summary-title"), `${title}.`);

  const topCpu = [...s.apps].sort((a, b) => b.cpuPct - a.cpuPct)[0];
  if (!topCpu || topCpu.cpuPct < NOTEWORTHY_CPU) {
    parts.push("No single app is loading the CPU.");
  } else {
    const procs = topCpu.processCount > 1 ? ` (${topCpu.processCount} processes)` : "";
    parts.push(`Biggest CPU user: ${appName(topCpu.name)}${procs}, at ${fmtPct(topCpu.cpuPct)} %.`);
  }

  const topGpu = [...s.apps].sort((a, b) => (b.gpuPct ?? 0) - (a.gpuPct ?? 0))[0];
  if (topGpu && (topGpu.gpuPct ?? 0) >= NOTEWORTHY_GPU) {
    parts.push(`Biggest GPU user: ${appName(topGpu.name)}, at ${fmtPct(topGpu.gpuPct!)} %.`);
  }

  if (s.cpu.tempC === null) {
    parts.push("CPU temperature is not measured yet.");
  }
  setText($("summary-detail"), parts.join(" "));
  setLevelClass($("summary"), level);
}

function worse(a: Level, b: Level): Level {
  return rank[b] > rank[a] ? b : a;
}
