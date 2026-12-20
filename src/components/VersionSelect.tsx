import type { VersionSummary } from "../types";

interface VersionSelectProps {
  versions: VersionSummary[];
  selectedVersion: string | null;
  loading: boolean;
  disabled: boolean;
  onChange: (versionId: string | null) => void;
  onRefresh: () => void;
}

export function VersionSelect({
  versions,
  selectedVersion,
  loading,
  disabled,
  onChange,
  onRefresh,
}: VersionSelectProps) {
  const hasSavedOfflineVersion =
    versions.length === 0 && Boolean(selectedVersion);

  return (
    <div className="space-y-1">
      <div className="flex items-center justify-between">
        <label
          htmlFor="version-select"
          className="text-xs font-medium text-zinc-300"
        >
          Minecraft Sürümü (Kararlı)
        </label>
        <button
          type="button"
          onClick={onRefresh}
          disabled={loading || disabled}
          className="rounded border border-zinc-700/80 bg-zinc-900 px-2 py-0.5 text-[11px] text-zinc-300 transition hover:border-zinc-600 hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-50"
        >
          {loading ? "Yenileniyor..." : "Yenile"}
        </button>
      </div>

      <select
        id="version-select"
        value={selectedVersion ?? ""}
        disabled={
          disabled || loading || (versions.length === 0 && !hasSavedOfflineVersion)
        }
        onChange={(e) => onChange(e.target.value || null)}
        className="w-full rounded-lg border border-zinc-800 bg-zinc-950/90 px-3 py-1.5 text-sm text-zinc-100 outline-none transition focus:border-emerald-500 disabled:cursor-not-allowed disabled:opacity-60"
      >
        {versions.length === 0 ? (
          hasSavedOfflineVersion && selectedVersion ? (
            <option value={selectedVersion}>
              {selectedVersion} (Yerel / Çevrimdışı)
            </option>
          ) : (
            <option value="">
              {loading ? "Sürümler çekiliyor..." : "Sürüm listesi alınamadı"}
            </option>
          )
        ) : (
          <>
            <option value="">Sürüm seçin...</option>
            {selectedVersion &&
              !versions.some((v) => v.id === selectedVersion) && (
                <option value={selectedVersion}>
                  {selectedVersion} (Kayıtlı)
                </option>
              )}
            {versions.map((v) => (
              <option key={v.id} value={v.id}>
                {v.id}
              </option>
            ))}
          </>
        )}
      </select>
    </div>
  );
}
