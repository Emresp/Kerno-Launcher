// Tauri IPC invoke ve event dinleyicileri (PLAN.md Bölüm 4 sözleşmesi).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Config, ProgressEvent, VersionSummary } from "../types";

export async function loadConfig(): Promise<Config> {
  return invoke<Config>("load_config");
}

export async function saveConfig(config: Config): Promise<void> {
  return invoke<void>("save_config", { config });
}

export async function fetchVersions(): Promise<VersionSummary[]> {
  return invoke<VersionSummary[]>("fetch_versions");
}

export async function installVersion(versionId: string): Promise<void> {
  return invoke<void>("install_version", { versionId });
}

export async function onDownloadProgress(
  handler: (event: ProgressEvent) => void
): Promise<UnlistenFn> {
  return listen<ProgressEvent>("download-progress", (event) => {
    handler(event.payload);
  });
}
