// "What is using your computer" table: grouped by app or per process, sortable by CPU or GPU.
// Rows are created once and updated in place each second (cheaper for WebView2 than rebuilding).
import type { SensorStatus, Snapshot } from "../types";
import { $, adapterShort, appName, fmtMem, fmtPct, loadLevel, setLevelClass, setText, setWidth } from "./format";

type View = "apps" | "procs";
type SortKey = "cpu" | "gpu";

const MAX_ROWS = 10;

interface Row {
  name: string;
  extra: string; // "8 processes" or "PID 1234"
  cpuPct: number;
  gpuPct: number | null;
  gpuAdapter: string | null;
  memMb: number;
}

interface BarRefs {
  bar: HTMLElement;
  fill: HTMLElement;
  val: HTMLElement;
  tag: HTMLElement;
}

interface RowEls {
  tr: HTMLTableRowElement;
  name: Text;
  extra: HTMLElement;
  cpu: BarRefs;
  gpuTd: HTMLTableCellElement;
  gpu: BarRefs;
  gpuNa: HTMLElement;
  mem: HTMLElement;
}

export class ProcessTable {
  private view: View = "apps";
  private sort: SortKey = "cpu";
  private last: Snapshot | null = null;
  private status: SensorStatus | null = null;
  private rows: RowEls[] = [];

  constructor() {
    document.querySelectorAll<HTMLButtonElement>(".tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        this.view = btn.dataset.view as View;
        document.querySelectorAll(".tab").forEach((b) => b.classList.toggle("active", b === btn));
        this.rerender();
      });
    });
    $("ptable-head").addEventListener("click", (e) => {
      const key = (e.target as HTMLElement).closest<HTMLElement>("th[data-sort]")?.dataset.sort;
      if (key === "cpu" || key === "gpu") {
        this.sort = key;
        this.rerender();
      }
    });
  }

  setStatus(status: SensorStatus): void {
    this.status = status;
  }

  render(s: Snapshot): void {
    this.last = s;
    const data: Row[] =
      this.view === "apps"
        ? s.apps.map((a) => ({
            name: appName(a.name),
            extra: a.processCount > 1 ? `${a.processCount} processes` : "",
            cpuPct: a.cpuPct,
            gpuPct: a.gpuPct,
            gpuAdapter: a.gpuAdapter,
            memMb: a.memMb,
          }))
        : s.processes.map((p) => ({
            name: p.name,
            extra: `PID ${p.pid}`,
            cpuPct: p.cpuPct,
            gpuPct: p.gpuPct,
            gpuAdapter: p.gpuAdapter,
            memMb: p.memMb,
          }));

    const val = (r: Row) => (this.sort === "cpu" ? r.cpuPct : (r.gpuPct ?? -1));
    data.sort((a, b) => val(b) - val(a));
    const shown = data.slice(0, MAX_ROWS);

    this.renderHead();
    // Scale bars against the busiest row (min 10 %) so small loads are still visible.
    const cpuScale = Math.max(10, ...shown.map((r) => r.cpuPct));
    const gpuScale = Math.max(10, ...shown.map((r) => r.gpuPct ?? 0));

    this.ensureRows(shown.length);
    shown.forEach((r, i) => this.fill(this.rows[i], r, cpuScale, gpuScale));
  }

  private rerender(): void {
    if (this.last) this.render(this.last);
  }

  private renderHead(): void {
    const head = $("ptable-head");
    const sig = `${this.view}/${this.sort}`;
    if (head.dataset.sig === sig) return;
    head.dataset.sig = sig;
    const tr = document.createElement("tr");
    const cols: [string, string, SortKey | null][] = [
      [this.view === "apps" ? "App" : "Process", "", null],
      ["CPU", "", "cpu"],
      ["GPU", "", "gpu"],
      ["Memory*", "num", null],
    ];
    for (const [label, cls, sortKey] of cols) {
      const th = document.createElement("th");
      th.textContent = label + (sortKey && sortKey === this.sort ? " ▼" : "");
      if (cls) th.className = cls;
      if (sortKey) {
        th.dataset.sort = sortKey;
        th.classList.add("sortable");
        th.title = `Sort by ${label}`;
      }
      tr.append(th);
    }
    head.replaceChildren(tr);
  }

  private ensureRows(n: number): void {
    const body = $("ptable-body");
    while (this.rows.length < n) {
      const r = createRow();
      this.rows.push(r);
      body.append(r.tr);
    }
    this.rows.forEach((r, i) => {
      r.tr.hidden = i >= n;
    });
  }

  private fill(el: RowEls, r: Row, cpuScale: number, gpuScale: number): void {
    // Text nodes / textContent only: process names are untrusted input.
    if (el.name.data !== r.name) el.name.data = r.name;
    setText(el.extra, r.extra);

    fillBar(el.cpu, r.cpuPct, cpuScale, `${fmtPct(r.cpuPct)} %`, "");

    if (r.gpuPct === null) {
      el.gpu.bar.parentElement!.hidden = true;
      el.gpuNa.hidden = false;
      el.gpuTd.title = this.status?.gpuProcess ?? "Per-process GPU data is not available.";
    } else {
      el.gpu.bar.parentElement!.hidden = false;
      el.gpuNa.hidden = true;
      const tag = r.gpuPct > 0 ? adapterShort(r.gpuAdapter) : "";
      fillBar(el.gpu, r.gpuPct, gpuScale, `${fmtPct(r.gpuPct)} %`, tag);
      el.gpuTd.title = r.gpuAdapter ?? "";
    }

    setText(el.mem, fmtMem(r.memMb));
  }
}

function createRow(): RowEls {
  const tr = document.createElement("tr");

  const nameTd = document.createElement("td");
  nameTd.className = "name";
  const name = document.createTextNode("");
  const extra = document.createElement("small");
  nameTd.append(name, extra);

  const cpuTd = document.createElement("td");
  cpuTd.className = "metric-cell";
  const cpu = createBar();
  cpuTd.append(cpu.bar.parentElement!);

  const gpuTd = document.createElement("td");
  gpuTd.className = "metric-cell";
  const gpu = createBar();
  const gpuNa = document.createElement("span");
  gpuNa.className = "na";
  gpuNa.textContent = "N/A";
  gpuNa.hidden = true;
  gpuTd.append(gpu.bar.parentElement!, gpuNa);

  const mem = document.createElement("td");
  mem.className = "num";

  tr.append(nameTd, cpuTd, gpuTd, mem);
  return { tr, name, extra, cpu, gpuTd, gpu, gpuNa, mem };
}

function createBar(): BarRefs {
  const cell = document.createElement("div");
  cell.className = "bar-cell";
  const bar = document.createElement("div");
  bar.className = "bar";
  const fill = document.createElement("div");
  fill.className = "fill";
  bar.append(fill);
  const val = document.createElement("span");
  val.className = "val";
  const tag = document.createElement("small");
  tag.className = "tag";
  cell.append(bar, val, tag);
  return { bar, fill, val, tag };
}

function fillBar(b: BarRefs, pct: number, scale: number, text: string, tag: string): void {
  setWidth(b.fill, (pct / scale) * 100);
  const lvl = loadLevel(pct);
  setLevelClass(b.fill, lvl === "ok" ? null : lvl);
  setText(b.val, text);
  setText(b.tag, tag);
}
