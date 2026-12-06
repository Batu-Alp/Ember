// One-sentence answer to "why is my laptop busy right now?".
import type { Snapshot } from "../types";
import { $, appName, fmtPct, loadLevel, loadWord, setLevelClass } from "./format";

/** Below this, no single app is worth calling out. */
const NOTEWORTHY_PCT = 2;

export function renderSummary(s: Snapshot): void {
  const cpu = s.cpu.usagePct;
  const top = s.apps[0];

  $("summary-title").textContent = `CPU load is ${loadWord(cpu).toLowerCase()} (${fmtPct(cpu)} %).`;

  let detail: string;
  if (!top || top.cpuPct < NOTEWORTHY_PCT) {
    detail = "No single app stands out. The system is mostly idle.";
  } else {
    const procs = top.processCount > 1 ? ` (${top.processCount} processes)` : "";
    detail = `Biggest user: ${appName(top.name)}${procs}, at ${fmtPct(top.cpuPct)} % of the CPU.`;
  }
  if (s.cpu.tempC === null) {
    detail += " Temperatures are not measured yet, so this is based on load only.";
  }
  $("summary-detail").textContent = detail;
  setLevelClass($("summary"), loadLevel(cpu));
}
