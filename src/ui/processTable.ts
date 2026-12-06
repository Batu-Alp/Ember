// "What is using your CPU" table with two views: grouped by app, or individual processes.
import type { Snapshot } from "../types";
import { $, appName, fmtMem, fmtPct, loadLevel, setLevelClass } from "./format";

type View = "apps" | "procs";

interface Row {
  name: string;
  extra: string; // "8 processes" or "PID 1234"
  cpuPct: number;
  memMb: number;
}

export class ProcessTable {
  private view: View = "apps";
  private last: Snapshot | null = null;

  constructor() {
    document.querySelectorAll<HTMLButtonElement>(".tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        this.view = btn.dataset.view as View;
        document.querySelectorAll(".tab").forEach((b) => b.classList.toggle("active", b === btn));
        if (this.last) this.render(this.last);
      });
    });
  }

  render(s: Snapshot): void {
    this.last = s;
    const rows: Row[] =
      this.view === "apps"
        ? s.apps.map((a) => ({
            name: appName(a.name),
            extra: a.processCount > 1 ? `${a.processCount} processes` : "",
            cpuPct: a.cpuPct,
            memMb: a.memMb,
          }))
        : s.processes.map((p) => ({
            name: p.name,
            extra: `PID ${p.pid}`,
            cpuPct: p.cpuPct,
            memMb: p.memMb,
          }));

    this.renderHead();
    // Scale bars against the busiest row (min 10 %) so small loads are still visible.
    const scale = Math.max(10, ...rows.map((r) => r.cpuPct));
    $("ptable-body").replaceChildren(...rows.map((r) => this.row(r, scale)));
  }

  private renderHead(): void {
    const head = $("ptable-head");
    if (head.dataset.view === this.view) return;
    head.dataset.view = this.view;
    const tr = document.createElement("tr");
    for (const [label, cls] of [
      [this.view === "apps" ? "App" : "Process", ""],
      ["CPU", ""],
      ["Memory*", "num"],
    ]) {
      const th = document.createElement("th");
      th.textContent = label;
      if (cls) th.className = cls;
      tr.append(th);
    }
    head.replaceChildren(tr);
  }

  private row(r: Row, scale: number): HTMLTableRowElement {
    const tr = document.createElement("tr");

    const name = document.createElement("td");
    name.className = "name";
    name.textContent = r.name; // textContent: process names are untrusted input
    if (r.extra) {
      const small = document.createElement("small");
      small.textContent = r.extra;
      name.append(small);
    }

    const cpu = document.createElement("td");
    cpu.className = "cpu";
    const cell = document.createElement("div");
    cell.className = "cpu-cell";
    const bar = document.createElement("div");
    bar.className = "bar";
    const fill = document.createElement("div");
    fill.className = "fill";
    fill.style.transition = "none";
    fill.style.width = `${(r.cpuPct / scale) * 100}%`;
    const lvl = loadLevel(r.cpuPct);
    setLevelClass(fill, lvl === "ok" ? null : lvl);
    bar.append(fill);
    const value = document.createElement("span");
    value.textContent = `${fmtPct(r.cpuPct)} %`;
    cell.append(bar, value);
    cpu.append(cell);

    const mem = document.createElement("td");
    mem.className = "num";
    mem.textContent = fmtMem(r.memMb);

    tr.append(name, cpu, mem);
    return tr;
  }
}
