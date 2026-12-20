// Tauri IPC invoke ve event dinleyicileri (PLAN.md Bölüm 4 sözleşmesi + v0.2.0 / v0.3.0 eklemeleri).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Config,
  GameExitEvent,
  GameLogEvent,
  JavaRuntimeProgressEvent,
  JavaVersionStatus,
  ManagedRuntimeInfo,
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

export async function listInstalledVersions(): Promise<string[]> {
  return invoke<string[]>("list_installed_versions");
}

export async function checkJava(requiredMajor: number): Promise<string | null> {
  return invoke<string | null>("check_java", { requiredMajor });
}

export async function checkJavaForVersion(
  versionId: string,
  forceRefresh = false
): Promise<JavaVersionStatus> {
  return invoke<JavaVersionStatus>("check_java_for_version", {
    versionId,
    forceRefresh,
  });
}

export async function installJavaRuntime(
  component: string
): Promise<ManagedRuntimeInfo> {
  return invoke<ManagedRuntimeInfo>("install_java_runtime", { component });
}

export async function listManagedRuntimes(): Promise<ManagedRuntimeInfo[]> {
  return invoke<ManagedRuntimeInfo[]>("list_managed_runtimes");
}

export async function deleteManagedRuntime(component: string): Promise<void> {
  return invoke<void>("delete_managed_runtime", { component });
}

export async function openGameDir(): Promise<void> {
  return invoke<void>("open_game_dir");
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

export async function onJavaRuntimeProgress(
  handler: (event: JavaRuntimeProgressEvent) => void
): Promise<UnlistenFn> {
  return listen<JavaRuntimeProgressEvent>("java-runtime-progress", (event) => {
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
