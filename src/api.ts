// Typed wrappers around Tauri invoke/listen. Keep all backend names in one place.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { SensorStatus, Snapshot } from "./types";

export function getHistory(): Promise<Snapshot[]> {
  return invoke<Snapshot[]>("get_history");
}

export function onSnapshot(cb: (s: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>("snapshot", (e) => cb(e.payload));
}

export function getStatus(): Promise<SensorStatus> {
  return invoke<SensorStatus>("get_status");
}

export function onStatus(cb: (s: SensorStatus) => void): Promise<UnlistenFn> {
  return listen<SensorStatus>("status", (e) => cb(e.payload));
}
