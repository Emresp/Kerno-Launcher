// Tauri IPC invoke köprüsü (PLAN.md Bölüm 4 sözleşmesi).

import { invoke } from "@tauri-apps/api/core";
import type { Config, VersionSummary } from "../types";

export async function loadConfig(): Promise<Config> {
  return invoke<Config>("load_config");
}

export async function saveConfig(config: Config): Promise<void> {
  return invoke<void>("save_config", { config });
}

export async function fetchVersions(): Promise<VersionSummary[]> {
  return invoke<VersionSummary[]>("fetch_versions");
}
