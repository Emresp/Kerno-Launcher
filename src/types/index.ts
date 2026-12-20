// Backend modelleriyle (src-tauri/src/models.rs) birebir uyumlu TypeScript arayüzleri.

export interface Config {
  username: string;
  ram_mb: number;
  game_dir: string;
  selected_version: string | null;
}

export interface VersionSummary {
  id: string;
  version_type: string;
  release_time: string;
  url: string;
}

export interface ProgressEvent {
  stage: string;
  current: number;
  total: number;
  file_name: string;
}

export interface GameLogEvent {
  level: "stdout" | "stderr";
  line: string;
}

export interface GameExitEvent {
  code: number | null;
}
