import type { JavaRuntimeProgressEvent, ProgressEvent } from "../types";

interface ProgressBarProps {
  progress: ProgressEvent | null;
  active: boolean;
}

interface JavaRuntimeProgressBarProps {
  progress: JavaRuntimeProgressEvent | null;
  active: boolean;
}

const STAGE_LABELS: Record<string, string> = {
  manifest: "Manifest hazırlanıyor",
  client: "İstemci (.jar) indiriliyor",
  libraries: "Kütüphaneler indiriliyor",
  natives: "Native kütüphaneler indiriliyor",
  assets: "Oyun varlıkları (Assets) indiriliyor",
  done: "Doğrulama ve kurulum tamamlandı",
};

const JAVA_STAGE_LABELS: Record<string, string> = {
  manifest: "Java manifesti hazırlanıyor",
  downloading: "Java runtime indiriliyor",
  verifying: "Java kurulumu doğrulanıyor",
  done: "Java kurulumu tamamlandı",
};

function formatMb(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(1);
}

export function ProgressBar({ progress, active }: ProgressBarProps) {
  if (!progress && !active) {
    return null;
  }

  const current = progress?.current ?? 0;
  const total = progress?.total ?? 0;
  const percent =
    total > 0 ? Math.min(100, Math.round((current / total) * 100)) : 0;
  const stageLabel =
    (progress && STAGE_LABELS[progress.stage]) ||
    (active ? "İndiriliyor..." : "Hazır");
  const isDone = progress?.stage === "done" && !active;

  return (
    <section
      aria-label="İndirme ilerlemesi"
      className="shrink-0 space-y-1.5 rounded-xl border border-zinc-800 bg-zinc-900/70 px-4 py-3"
    >
      <div className="flex items-center justify-between text-xs">
        <span className="font-medium text-zinc-200">{stageLabel}</span>
        <span className="font-mono text-zinc-400">
          {total > 0 ? `${current} / ${total} (%${percent})` : "Hazırlanıyor..."}
        </span>
      </div>

      <div className="h-2 w-full overflow-hidden rounded-full bg-zinc-800">
        <div
          className={`h-full rounded-full transition-all duration-150 ${
            isDone ? "bg-emerald-500" : "bg-sky-500"
          }`}
          style={{ width: `${total > 0 ? percent : 15}%` }}
        />
      </div>

      <p
        className="truncate font-mono text-[11px] text-zinc-400"
        title={progress?.file_name ?? ""}
      >
        {progress?.file_name || "Dosya listesi hazırlanıyor..."}
      </p>
    </section>
  );
}

export function JavaRuntimeProgressBar({
  progress,
  active,
}: JavaRuntimeProgressBarProps) {
  if (!progress && !active) {
    return null;
  }

  const currentFiles = progress?.current_files ?? 0;
  const totalFiles = progress?.total_files ?? 0;
  const downloadedBytes = progress?.downloaded_bytes ?? 0;
  const totalBytes = progress?.total_bytes ?? 0;
  const percent = Math.min(100, Math.max(0, progress?.percent ?? 0));
  const stageLabel =
    (progress && JAVA_STAGE_LABELS[progress.stage]) ||
    (active ? "Java kuruluyor..." : "Hazır");
  const isDone = progress?.stage === "done" && !active;

  return (
    <section
      aria-label="Java runtime kurulum ilerlemesi"
      className="shrink-0 space-y-1.5 rounded-xl border border-amber-900/60 bg-zinc-900/75 px-4 py-3"
    >
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
        <span className="font-medium text-zinc-100">
          {stageLabel}
          {progress?.component && (
            <span className="ml-1.5 font-mono text-[11px] font-normal text-zinc-400">
              ({progress.component})
            </span>
          )}
        </span>

        <span className="font-mono text-[11px] text-zinc-300">
          {totalFiles > 0
            ? `${currentFiles}/${totalFiles} dosya · ${formatMb(downloadedBytes)} / ${formatMb(totalBytes)} MB (%${percent})`
            : "Manifest alınıyor..."}
        </span>
      </div>

      <div className="h-2 w-full overflow-hidden rounded-full bg-zinc-800">
        <div
          className={`h-full rounded-full transition-all duration-150 ${
            isDone ? "bg-emerald-500" : "bg-amber-500"
          }`}
          style={{ width: `${totalFiles > 0 ? Math.max(percent, 2) : 15}%` }}
        />
      </div>

      <p
        className="truncate font-mono text-[11px] text-zinc-400"
        title={progress?.file_name ?? ""}
      >
        {progress?.file_name || "Mojang Java manifesti hazırlanıyor..."}
      </p>
    </section>
  );
}
