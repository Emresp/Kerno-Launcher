import type { VersionSummary } from "../types";

interface VersionSelectProps {
  versions: VersionSummary[];
  selectedVersion: string | null;
  loading: boolean;
  onChange: (versionId: string | null) => void;
  onRefresh: () => void;
}

export function VersionSelect({
  versions,
  selectedVersion,
  loading,
  onChange,
  onRefresh,
}: VersionSelectProps) {
  return (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between">
        <label
          htmlFor="version-select"
          className="text-sm font-medium text-zinc-200"
        >
          Minecraft Sürümü (Kararlı / Release)
        </label>
        <button
          type="button"
          onClick={onRefresh}
          disabled={loading}
          className="rounded-md border border-zinc-700 bg-zinc-900 px-2.5 py-1 text-xs text-zinc-300 transition hover:border-zinc-600 hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-50"
        >
          {loading ? "Yükleniyor..." : "Listeyi Yenile"}
        </button>
      </div>

      <select
        id="version-select"
        value={selectedVersion ?? ""}
        disabled={loading || versions.length === 0}
        onChange={(e) => onChange(e.target.value || null)}
        className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100 outline-none transition focus:border-emerald-500 disabled:cursor-not-allowed disabled:opacity-60"
      >
        {versions.length === 0 ? (
          <option value="">
            {loading ? "Sürümler çekiliyor..." : "Sürüm listesi alınamadı"}
          </option>
        ) : (
          <>
            <option value="">Sürüm seçin...</option>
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
