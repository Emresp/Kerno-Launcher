import type { JavaVersionStatus } from "../types";

interface JavaStatusBadgeProps {
  versionId: string | null;
  status: JavaVersionStatus | null;
  loading: boolean;
  error: string | null;
  disabled: boolean;
  onRefresh: () => void;
}

export function JavaStatusBadge({
  versionId,
  status,
  loading,
  error,
  disabled,
  onRefresh,
}: JavaStatusBadgeProps) {
  if (!versionId) {
    return (
      <div className="flex items-center gap-2 text-xs text-zinc-500">
        <span>Java durumu için bir sürüm seçin.</span>
      </div>
    );
  }

  let badgeClass =
    "border-zinc-800 bg-zinc-900/90 text-zinc-400";
  let dotClass = "bg-zinc-500";
  let label = "Java kontrol ediliyor...";
  let tooltip = "";

  if (loading) {
    badgeClass = "border-zinc-700/80 bg-zinc-900 text-zinc-300";
    dotClass = "bg-zinc-400 animate-pulse";
    label = "Java kontrol ediliyor...";
  } else if (error) {
    badgeClass = "border-zinc-700/80 bg-zinc-900/90 text-zinc-400";
    dotClass = "bg-zinc-500";
    label = "Java bilgisi alınamadı";
    tooltip = error;
  } else if (status) {
    if (status.status === "ready") {
      badgeClass =
        "border-emerald-800/70 bg-emerald-950/50 text-emerald-300";
      dotClass = "bg-emerald-400";
      const detected = status.detected_major ?? status.required_major;
      label =
        detected === status.required_major
          ? `Java ${detected} Hazır`
          : `Java ${detected} Hazır (Gereken: ${status.required_major}+)`;
      tooltip = status.selected_path ?? "";
    } else if (status.status === "mismatch") {
      badgeClass = "border-amber-800/80 bg-amber-950/50 text-amber-300";
      dotClass = "bg-amber-400";
      const foundText =
        status.detected_major !== null
          ? `Sistemde: ${status.detected_major}`
          : "Uyumsuz sürüm";
      label = `Java ${status.required_major} Gerekli (${foundText})`;
      tooltip = `Bu sürüm için en az Java ${status.required_major} gereklidir.`;
    } else {
      badgeClass = "border-amber-800/80 bg-amber-950/50 text-amber-300";
      dotClass = "bg-amber-400";
      label = `Java ${status.required_major} Gerekli (Sistemde Java yok)`;
      tooltip = `Adoptium/Temurin üzerinden Java ${status.required_major} kurun.`;
    }
  }

  return (
    <div className="flex items-center gap-2">
      <div
        title={tooltip || undefined}
        className={`inline-flex items-center gap-2 rounded-lg border px-2.5 py-1 text-xs font-medium ${badgeClass}`}
      >
        <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${dotClass}`} />
        <span>{label}</span>
      </div>

      <button
        type="button"
        onClick={onRefresh}
        disabled={loading || disabled}
        title="Sistemdeki Java kurulumlarını yeniden tara"
        aria-label="Java durumunu yenile"
        className="inline-flex h-7 w-7 items-center justify-center rounded-lg border border-zinc-800 bg-zinc-900 text-zinc-400 transition hover:border-zinc-700 hover:bg-zinc-800 hover:text-zinc-200 disabled:cursor-not-allowed disabled:opacity-45"
      >
        <svg
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.75}
          strokeLinecap="round"
          strokeLinejoin="round"
          className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`}
          aria-hidden="true"
        >
          <path d="M16 10a6 6 0 1 1-1.55-4.02" />
          <path d="M16 4v2.75h-2.75" />
        </svg>
      </button>
    </div>
  );
}
