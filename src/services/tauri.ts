// Tauri IPC invoke ve event dinleyicileri (PLAN.md Bölüm 4 sözleşmesi).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Config,
  GameExitEvent,
  GameLogEvent,
  ProgressEvent,
  VersionSummary,
} from "../types";

export async function loadConfig(): Promise<Config> {
  return invoke<Config>("load_config");
}

export async function saveConfig(config: Config): Promise<void> {
  return invoke<void>("save_config", { config });
}

export async function fetchVersions(): Promise<VersionSummary[]> {
  return invoke<VersionSummary[]>("fetch_versions");
}

export async function checkJava(requiredMajor: number): Promise<string | null> {
  return invoke<string | null>("check_java", { requiredMajor });
}

export async function installVersion(versionId: string): Promise<void> {
  return invoke<void>("install_version", { versionId });
}

export async function launchGame(versionId: string): Promise<void> {
  return invoke<void>("launch_game", { versionId });
}

export async function onDownloadProgress(
  handler: (event: ProgressEvent) => void
): Promise<UnlistenFn> {
  return listen<ProgressEvent>("download-progress", (event) => {
    handler(event.payload);
  });
}

export async function onGameLog(
  handler: (event: GameLogEvent) => void
): Promise<UnlistenFn> {
  return listen<GameLogEvent>("game-log", (event) => {
    handler(event.payload);
  });
}

export async function onGameExit(
  handler: (event: GameExitEvent) => void
): Promise<UnlistenFn> {
  return listen<GameExitEvent>("game-exit", (event) => {
    handler(event.payload);
  });
}
