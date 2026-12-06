// Typed wrappers around Tauri invoke/listen. Keep all backend names in one place.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Snapshot } from "./types";

export function getHistory(): Promise<Snapshot[]> {
  return invoke<Snapshot[]>("get_history");
}

export function onSnapshot(cb: (s: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>("snapshot", (e) => cb(e.payload));
}
