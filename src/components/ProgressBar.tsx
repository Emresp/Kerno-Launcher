import type { ProgressEvent } from "../types";

interface ProgressBarProps {
  progress: ProgressEvent | null;
  installing: boolean;
}

const STAGE_LABELS: Record<string, string> = {
  manifest: "Manifest hazırlanıyor",
  client: "İstemci (.jar) indiriliyor",
  libraries: "Kütüphaneler indiriliyor",
  natives: "Native kütüphaneler indiriliyor",
  assets: "Oyun varlıkları (Assets) indiriliyor",
  done: "Kurulum tamamlandı",
};

export function ProgressBar({ progress, installing }: ProgressBarProps) {
  if (!progress && !installing) {
    return null;
  }

  const current = progress?.current ?? 0;
  const total = progress?.total ?? 0;
  const percent =
    total > 0 ? Math.min(100, Math.round((current / total) * 100)) : 0;
  const stageLabel =
    (progress && STAGE_LABELS[progress.stage]) ||
    (installing ? "İndiriliyor..." : "Hazır");
  const isDone = progress?.stage === "done" && !installing;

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
