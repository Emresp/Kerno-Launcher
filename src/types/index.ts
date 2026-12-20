// Backend modelleriyle (src-tauri/src/models.rs) birebir uyumlu TypeScript arayüzleri.

export type TabId = "play" | "profiles" | "console" | "settings";

export interface Config {
  schema_version: number;
  active_profile_id: string;
  username: string;
  ram_mb: number;
  game_dir: string;
  selected_version: string | null;
}

export interface Profile {
  id: string;
  name: string;
  version_id: string | null;
  memory_mb: number | null;
  created_at: number;
}

export interface CreateProfileInput {
  name: string;
  version_id: string | null;
  memory_mb: number | null;
}

export interface UpdateProfileInput {
  id: string;
  name: string;
  version_id: string | null;
  memory_mb: number | null;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  release_url: string | null;
  release_name: string | null;
  status: "up_to_date" | "update_available" | "not_found" | "error" | string;
  message: string;
}

export interface VersionSummary {
  id: string;
  version_type: string;
  release_time: string;
  url: string;
}

export interface JavaVersionStatus {
  version_id: string;
  status: "ready" | "mismatch" | "missing";
  compatible: boolean;
  required_major: number;
  required_component: string;
  detected_major: number | null;
  source: "system" | "managed" | null;
  installed_majors: number[];
  selected_path: string | null;
}

export interface JavaRuntimeProgressEvent {
  component: string;
  stage: "manifest" | "downloading" | "verifying" | "done" | string;
  current_files: number;
  total_files: number;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  file_name: string;
}

export interface ManagedRuntimeInfo {
  component: string;
  major_version: number | null;
  size_bytes: number;
  valid: boolean;
  java_path: string;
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
