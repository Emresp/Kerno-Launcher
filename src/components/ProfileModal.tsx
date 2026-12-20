import { useEffect, useState } from "react";
import type { Profile, VersionSummary } from "../types";
import { VersionSelect } from "./VersionSelect";

interface ProfileModalProps {
  open: boolean;
  mode: "create" | "edit";
  initialProfile: Profile | null;
  defaultVersionId: string | null;
  defaultRamMb: number;
  versions: VersionSummary[];
  installedVersions: string[];
  loadingVersions: boolean;
  submitting: boolean;
  onRefreshVersions: () => void;
  onSubmit: (values: {
    id?: string;
    name: string;
    version_id: string | null;
    memory_mb: number | null;
  }) => Promise<void>;
  onCancel: () => void;
}

const RAM_PRESETS: Array<{ label: string; mb: number }> = [
  { label: "2 GB", mb: 2048 },
  { label: "4 GB", mb: 4096 },
  { label: "6 GB", mb: 6144 },
  { label: "8 GB", mb: 8192 },
];

const MIN_RAM_MB = 512;
const MAX_RAM_MB = 32768;

export function ProfileModal({
  open,
  mode,
  initialProfile,
  defaultVersionId,
  defaultRamMb,
  versions,
  installedVersions,
  loadingVersions,
  submitting,
  onRefreshVersions,
  onSubmit,
  onCancel,
}: ProfileModalProps) {
  const [name, setName] = useState("");
  const [versionId, setVersionId] = useState<string | null>(null);
  const [ramMode, setRamMode] = useState<"default" | "preset" | "custom">(
    "default"
  );
  const [memoryMb, setMemoryMb] = useState<number>(defaultRamMb);

  useEffect(() => {
    if (!open) return;

    if (mode === "edit" && initialProfile) {
      setName(initialProfile.name);
      setVersionId(initialProfile.version_id ?? null);
      if (initialProfile.memory_mb === null) {
        setRamMode("default");
        setMemoryMb(defaultRamMb);
      } else if (RAM_PRESETS.some((p) => p.mb === initialProfile.memory_mb)) {
        setRamMode("preset");
        setMemoryMb(initialProfile.memory_mb);
      } else {
        setRamMode("custom");
        setMemoryMb(initialProfile.memory_mb);
      }
    } else {
      setName("");
      setVersionId(defaultVersionId ?? null);
      setRamMode("default");
      setMemoryMb(defaultRamMb);
    }
  }, [open, mode, initialProfile, defaultVersionId, defaultRamMb]);

  useEffect(() => {
    if (!open) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !submitting) {
        onCancel();
      }
    };

    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [open, submitting, onCancel]);

  if (!open) return null;

  const trimmedName = name.trim();
  const nameValid = trimmedName.length >= 1 && trimmedName.length <= 40;
  const effectiveMemoryMb = ramMode === "default" ? null : memoryMb;
  const ramValid =
    effectiveMemoryMb === null ||
    (Number.isInteger(effectiveMemoryMb) &&
      effectiveMemoryMb >= MIN_RAM_MB &&
      effectiveMemoryMb <= MAX_RAM_MB);

  const handleFormSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (submitting || !nameValid || !ramValid) return;

    await onSubmit({
      id: mode === "edit" ? initialProfile?.id : undefined,
      name: trimmedName,
      version_id: versionId && versionId.trim() ? versionId.trim() : null,
      memory_mb: effectiveMemoryMb,
    });
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="profile-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-[2px]"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !submitting) {
          onCancel();
        }
      }}
    >
      <form
        onSubmit={handleFormSubmit}
        className="w-full max-w-md overflow-visible rounded-2xl border border-zinc-800 bg-zinc-900 shadow-2xl shadow-black/70"
      >
        {/* Başlık */}
        <div className="flex items-start justify-between gap-3 rounded-t-2xl border-b border-zinc-800/90 px-5 py-4">
          <div>
            <h2
              id="profile-modal-title"
              className="text-sm font-semibold text-zinc-100"
            >
              {mode === "create" ? "Yeni Profil Oluştur" : "Profili Düzenle"}
            </h2>
            <p className="text-[11px] text-zinc-400">
              {mode === "create"
                ? "Dünyalar ve ayarlar mc_data/instances/ altında izole saklanır."
                : `Klasör kimliği: ${initialProfile?.id ?? ""}`}
            </p>
          </div>

          <button
            type="button"
            disabled={submitting}
            onClick={onCancel}
            aria-label="Pencereyi kapat"
            className="rounded-md px-1.5 py-0.5 text-xs text-zinc-400 transition hover:bg-zinc-800 hover:text-zinc-200 disabled:opacity-50"
          >
            ✕
          </button>
        </div>

        {/* Form Alanları */}
        <div className="space-y-4 px-5 py-4">
          {/* Profil Adı */}
          <div className="space-y-1.5">
            <div className="flex items-center justify-between">
              <label
                htmlFor="profile-name-input"
                className="text-xs font-medium text-zinc-300"
              >
                Profil Adı
              </label>
              <span
                className={`text-[11px] ${
                  name.length > 0 && !nameValid
                    ? "text-red-400"
                    : "text-zinc-500"
                }`}
              >
                {trimmedName.length}/40
              </span>
            </div>
            <input
              id="profile-name-input"
              type="text"
              autoFocus
              maxLength={40}
              disabled={submitting}
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Örn. Survival 1.21, PvP 1.8.9"
              className="w-full rounded-lg border border-zinc-800 bg-zinc-950/90 px-3 py-2 text-sm text-zinc-100 outline-none transition focus:border-emerald-500 disabled:opacity-60"
            />
          </div>

          {/* Aranabilir Minecraft Sürümü Seçici (Uygulamadaki Tek Sürüm Seçici) */}
          <VersionSelect
            versions={versions}
            installedVersions={installedVersions}
            selectedVersion={versionId}
            loading={loadingVersions}
            disabled={submitting}
            onChange={setVersionId}
            onRefresh={onRefreshVersions}
          />

          {/* Bellek (RAM) */}
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-xs font-medium text-zinc-300">
                Bellek (RAM) Limiti
              </span>
              <span className="font-mono text-[11px] text-zinc-400">
                {ramMode === "default"
                  ? `Global (${(defaultRamMb / 1024).toFixed(1)} GB)`
                  : ramValid
                    ? `Profil: ${(memoryMb / 1024).toFixed(1)} GB`
                    : "Geçersiz"}
              </span>
            </div>

            <div className="flex flex-wrap items-center gap-1.5">
              <button
                type="button"
                disabled={submitting}
                onClick={() => setRamMode("default")}
                className={`rounded-lg border px-2.5 py-1 text-[11px] font-medium transition ${
                  ramMode === "default"
                    ? "border-emerald-600/80 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-800 bg-zinc-950/80 text-zinc-300 hover:border-zinc-700"
                }`}
              >
                Global
              </button>

              {RAM_PRESETS.map((preset) => {
                const selected =
                  ramMode === "preset" && memoryMb === preset.mb;
                return (
                  <button
                    key={preset.mb}
                    type="button"
                    disabled={submitting}
                    onClick={() => {
                      setRamMode("preset");
                      setMemoryMb(preset.mb);
                    }}
                    className={`rounded-lg border px-2.5 py-1 text-[11px] font-medium transition ${
                      selected
                        ? "border-emerald-600/80 bg-emerald-950/60 text-emerald-200"
                        : "border-zinc-800 bg-zinc-950/80 text-zinc-300 hover:border-zinc-700"
                    }`}
                  >
                    {preset.label}
                  </button>
                );
              })}

              <button
                type="button"
                disabled={submitting}
                onClick={() => setRamMode("custom")}
                className={`rounded-lg border px-2.5 py-1 text-[11px] font-medium transition ${
                  ramMode === "custom"
                    ? "border-emerald-600/80 bg-emerald-950/60 text-emerald-200"
                    : "border-zinc-800 bg-zinc-950/80 text-zinc-300 hover:border-zinc-700"
                }`}
              >
                Özel
              </button>
            </div>

            {ramMode === "custom" && (
              <div className="flex items-center gap-2.5 pt-1">
                <input
                  type="number"
                  min={MIN_RAM_MB}
                  max={MAX_RAM_MB}
                  step={256}
                  disabled={submitting}
                  value={Number.isNaN(memoryMb) ? "" : memoryMb}
                  onChange={(e) => {
                    const val = Number.parseInt(e.target.value, 10);
                    setMemoryMb(Number.isNaN(val) ? 0 : val);
                  }}
                  className={`w-28 rounded-lg border bg-zinc-950 px-2.5 py-1 font-mono text-xs text-zinc-100 outline-none ${
                    ramValid
                      ? "border-zinc-800 focus:border-emerald-500"
                      : "border-red-700 focus:border-red-500"
                  }`}
                />
                <span
                  className={`text-[11px] ${
                    ramValid ? "text-zinc-500" : "text-red-400"
                  }`}
                >
                  {MIN_RAM_MB} – {MAX_RAM_MB} MB
                </span>
              </div>
            )}
          </div>
        </div>

        {/* Butonlar */}
        <div className="flex items-center justify-end gap-2 rounded-b-2xl border-t border-zinc-800/90 bg-zinc-950/45 px-5 py-3.5">
          <button
            type="button"
            disabled={submitting}
            onClick={onCancel}
            className="rounded-lg border border-zinc-700 bg-zinc-800 px-4 py-1.5 text-xs font-medium text-zinc-200 transition hover:bg-zinc-700 disabled:opacity-50"
          >
            Vazgeç
          </button>
          <button
            type="submit"
            disabled={submitting || !nameValid || !ramValid}
            className="rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-45"
          >
            {submitting
              ? "Kaydediliyor..."
              : mode === "create"
                ? "Profil Oluştur"
                : "Kaydet"}
          </button>
        </div>
      </form>
    </div>
  );
}
