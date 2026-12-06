// Mirrors src-tauri/src/model.rs (serde camelCase). `null` means N/A — never a fake value.

export interface Snapshot {
  tsMs: number;
  cpu: CpuSnapshot;
  gpu: GpuSnapshot | null;
  processes: ProcessSample[];
  apps: AppGroup[];
  selfUsage: SelfUsage;
}

export interface AppGroup {
  name: string;
  cpuPct: number;
  gpuPct: number | null;
  memMb: number;
  processCount: number;
}

export interface CpuSnapshot {
  usagePct: number;
  perCorePct: number[];
  tempC: number | null;
}

export interface GpuSnapshot {
  name: string;
  usagePct: number | null;
  tempC: number | null;
  vramUsedMb: number | null;
  vramTotalMb: number | null;
}

export interface ProcessSample {
  pid: number;
  name: string;
  cpuPct: number;
  gpuPct: number | null;
  memMb: number;
}

export interface SelfUsage {
  cpuPct: number;
  memMb: number;
  processCount: number;
  sampleMs: number;
}
