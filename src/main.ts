// Entry point: wires backend events to the UI modules.
import { getHistory, getStatus, onSnapshot, onStatus } from "./api";
import type { SensorStatus, Snapshot } from "./types";
import { renderCpuCard } from "./ui/cpuCard";
import { renderGpuCard } from "./ui/gpuCard";
import { renderSummary } from "./ui/summary";
import { ProcessTable } from "./ui/processTable";
import { $, setText } from "./ui/format";

const STALE_AFTER_MS = 3000;

const table = new ProcessTable();
let lastSnap: Snapshot | null = null;
let status: SensorStatus | null = null;

function render(s: Snapshot): void {
  lastSnap = s;
  renderSummary(s);
  renderCpuCard(s, status);
  renderGpuCard(s, status);
  table.render(s);

  const u = s.selfUsage;
  const helpers = u.processCount > 1 ? ` (app + ${u.processCount - 1} WebView2 helper processes)` : "";
  setText($("self"), `Ember itself uses ${u.cpuPct.toFixed(1)} % CPU${helpers}.`);
  updateStatus();
}

function setStatus(s: SensorStatus): void {
  status = s;
  table.setStatus(s);
  if (lastSnap) render(lastSnap);
}

/** "Live" when data is fresh, "No new data" if the sampler stops sending. */
function updateStatus(): void {
  const el = $("status");
  const text = $("status-text");
  if (!lastSnap) return;
  const age = Date.now() - lastSnap.tsMs;
  const time = new Date(lastSnap.tsMs).toLocaleTimeString();
  const stale = age > STALE_AFTER_MS;
  el.classList.toggle("live", !stale);
  el.classList.toggle("stale", stale);
  setText(text, stale ? `No new data since ${time}` : `Live · updated ${time}`);
}

async function start(): Promise<void> {
  await onStatus(setStatus);
  await onSnapshot(render);
  setStatus(await getStatus());
  const last = (await getHistory()).at(-1);
  if (last) render(last);
  setInterval(updateStatus, 1000);
}

start().catch((e) => {
  setText($("summary-title"), "Cannot reach the Ember backend.");
  setText($("summary-detail"), String(e));
});
