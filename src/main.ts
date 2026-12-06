// Entry point: wires backend events to the UI modules.
import { getHistory, onSnapshot } from "./api";
import type { Snapshot } from "./types";
import { renderCpuCard } from "./ui/cpuCard";
import { renderSummary } from "./ui/summary";
import { ProcessTable } from "./ui/processTable";
import { $ } from "./ui/format";

const STALE_AFTER_MS = 3000;

const table = new ProcessTable();
let lastSnap: Snapshot | null = null;

function render(s: Snapshot): void {
  lastSnap = s;
  renderSummary(s);
  renderCpuCard(s);
  table.render(s);

  const u = s.selfUsage;
  const helpers = u.processCount > 1 ? ` (app + ${u.processCount - 1} WebView2 helper processes)` : "";
  $("self").textContent = `Ember itself uses ${u.cpuPct.toFixed(1)} % CPU${helpers}.`;
  updateStatus();
}

/** "Live" when data is fresh, "No new data" if the sampler stops sending. */
function updateStatus(): void {
  const status = $("status");
  const text = $("status-text");
  if (!lastSnap) return;
  const age = Date.now() - lastSnap.tsMs;
  const time = new Date(lastSnap.tsMs).toLocaleTimeString();
  const stale = age > STALE_AFTER_MS;
  status.classList.toggle("live", !stale);
  status.classList.toggle("stale", stale);
  text.textContent = stale ? `No new data since ${time}` : `Live · updated ${time}`;
}

async function start(): Promise<void> {
  await onSnapshot(render);
  const last = (await getHistory()).at(-1);
  if (last) render(last);
  setInterval(updateStatus, 1000);
}

start().catch((e) => {
  $("summary-title").textContent = "Cannot reach the Ember backend.";
  $("summary-detail").textContent = String(e);
});
