import { useState } from "react";
import type {
  Config,
  ManagedRuntimeInfo,
  Profile,
  UpdateCheckResult,
} from "../types";

interface SettingsViewProps {
  config: Config;
  activeProfile: Profile | null;
  busy: boolean;
  saving: boolean;
  gameRunning: boolean;
  usernameValid: boolean;
  managedRuntimes: ManagedRuntimeInfo[];
  loadingRuntimes: boolean;
  deletingRuntime: string | null;
  checkingUpdate: boolean;
  updateResult: UpdateCheckResult | null;
  onChangeConfig: (next: Config) => void;
  onSave: () => Promise<void>;
  onOpenGameDir: () => Promise<void>;
  onDeleteRuntime: (component: string) => Promise<void>;
  onCheckForUpdates: () => Promise<void>;
}

const RAM_PRESETS: Array<{ label: string; mb: number }> = [
  { label: "2 GB", mb: 2048 },
  { label: "4 GB", mb: 4096 },
  { label: "6 GB", mb: 6144 },
  { label: "8 GB", mb: 8192 },
];

const MIN_RAM_MB = 512;
const MAX_RAM_MB = 32768;

function formatDiskMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function SettingsView({
  config,
  activeProfile,
  busy,
  saving,
  gameRunning,
  usernameValid,
  managedRuntimes,
  loadingRuntimes,
  deletingRuntime,
  checkingUpdate,
  updateResult,
  onChangeConfig,
  onSave,
  onOpenGameDir,
  onDeleteRuntime,
  onCheckForUpdates,
}: SettingsViewProps) {
  const isPreset = RAM_PRESETS.some((p) => p.mb === config.ram_mb);
  const [customMode, setCustomMode] = useState<boolean>(!isPreset);
  const [openingDir, setOpeningDir] = useState<boolean>(false);
  const [confirmDeleteComponent, setConfirmDeleteComponent] = useState<
    string | null
  >(null);
  const [copiedUrl, setCopiedUrl] = useState<boolean>(false);

  const handleCopyReleaseUrl = async (url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      setCopiedUrl(true);
      window.setTimeout(() => setCopiedUrl(false), 1800);
    } catch {
      // Pano erişimi yoksa sessiz geç
    }
  };

  const ramValid =
    Number.isInteger(config.ram_mb) &&
    config.ram_mb >= MIN_RAM_MB &&
    config.ram_mb <= MAX_RAM_MB;
  const gameDirValid = config.game_dir.trim().length > 0;
  const showCustomInput = customMode || !isPreset;

  const handleOpenDirClick = async () => {
    setOpeningDir(true);
    try {
      await onOpenGameDir();
    } finally {
      setOpeningDir(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (busy || !ramValid || !gameDirValid || !usernameValid) return;
    await onSave();
  };

  const handleConfirmDelete = async (component: string) => {
    setConfirmDeleteComponent(null);
    await onDeleteRuntime(component);
  };

  return (
    <form
      onSubmit={handleSubmit}
      className="flex min-h-0 flex-1 flex-col justify-between gap-3.5"
    >
      <div className="min-h-0 flex-1 space-y-3.5 overflow-y-auto pr-0.5">
        {/* Bellek (RAM) Ayarı */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Bellek (RAM) Limiti
              </h2>
              <p className="text-[11px] text-zinc-500">
                Genel varsayılan JVM bellek üst sınırı (-Xmx)
              </p>
            </div>
            <span className="rounded-md border border-zinc-800 bg-zinc-950 px-2.5 py-1 font-mono text-xs text-zinc-300">
              {ramValid
                ? `${(config.ram_mb / 1024).toFixed(1)} GB (${config.ram_mb} MB)`
                : "Geçersiz değer"}
            </span>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            {RAM_PRESETS.map((preset) => {
              const selected = !customMode && config.ram_mb === preset.mb;
              return (
                <button
                  key={preset.mb}
                  type="button"
                  disabled={busy}
                  onClick={() => {
                    setCustomMode(false);
                    onChangeConfig({ ...config, ram_mb: preset.mb });
                  }}
                  className={`rounded-lg border px-3.5 py-1.5 text-xs font-medium transition disabled:cursor-not-allowed disabled:opacity-50 ${
                    selected
                      ? "border-emerald-600/80 bg-emerald-950/60 text-emerald-200"
                      : "border-zinc-800 bg-zinc-950/80 text-zinc-300 hover:border-zinc-700 hover:bg-zinc-800/70"
                  }`}
                >
                  {preset.label}
                </button>
              );
            })}

            <button
              type="button"
              disabled={busy}
              onClick={() => setCustomMode(true)}
              className={`rounded-lg border px-3.5 py-1.5 text-xs font-medium transition disabled:cursor-not-allowed disabled:opacity-50 ${
                showCustomInput
                  ? "border-emerald-600/80 bg-emerald-950/60 text-emerald-200"
                  : "border-zinc-800 bg-zinc-950/80 text-zinc-300 hover:border-zinc-700 hover:bg-zinc-800/70"
              }`}
            >
              Özel
            </button>
          </div>

          {showCustomInput && (
            <div className="flex items-center gap-3 pt-1">
              <label htmlFor="custom-ram-mb" className="text-xs text-zinc-400">
                Özel Değer (MB):
              </label>
              <input
                id="custom-ram-mb"
                type="number"
                min={MIN_RAM_MB}
                max={MAX_RAM_MB}
                step={256}
                disabled={busy}
                value={Number.isNaN(config.ram_mb) ? "" : config.ram_mb}
                onChange={(e) => {
                  const val = Number.parseInt(e.target.value, 10);
                  onChangeConfig({
                    ...config,
                    ram_mb: Number.isNaN(val) ? 0 : val,
                  });
                }}
                className={`w-32 rounded-lg border bg-zinc-950 px-3 py-1.5 font-mono text-xs text-zinc-100 outline-none transition disabled:cursor-not-allowed disabled:opacity-60 ${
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
                {MIN_RAM_MB} MB – {MAX_RAM_MB} MB arası
              </span>
            </div>
          )}

          {activeProfile && activeProfile.memory_mb !== null && (
            <p className="text-[11px] text-zinc-500">
              Not: Aktif profil (<span className="text-zinc-300">{activeProfile.name}</span>) kendi{" "}
              <span className="font-mono text-zinc-300">
                {(activeProfile.memory_mb / 1024).toFixed(1)} GB
              </span>{" "}
              limitini kullanıyor; profil bazlı RAM&apos;i Profiller sekmesinden düzenleyebilirsiniz.
            </p>
          )}
        </section>

        {/* İzole Oyun Dizini */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Oyun Dizini (mc_data)
              </h2>
              <p className="text-[11px] text-zinc-500">
                Paylaşılan sürüm/Java dosyaları ve izole profiller (<code className="font-mono">instances/</code>) burada tutulur.
              </p>
            </div>
            {!gameDirValid && (
              <span className="text-[11px] text-red-400">Dizin boş olamaz</span>
            )}
          </div>

          <div className="flex items-center gap-2">
            <input
              id="game-dir"
              type="text"
              value={config.game_dir}
              disabled={busy}
              onChange={(e) =>
                onChangeConfig({ ...config, game_dir: e.target.value })
              }
              placeholder="mc_data"
              className={`min-w-0 flex-1 rounded-lg border bg-zinc-950/90 px-3 py-2 font-mono text-xs text-zinc-200 outline-none transition disabled:cursor-not-allowed disabled:opacity-60 ${
                gameDirValid
                  ? "border-zinc-800 focus:border-emerald-500"
                  : "border-red-700 focus:border-red-500"
              }`}
            />

            <button
              type="button"
              onClick={handleOpenDirClick}
              disabled={openingDir || !gameDirValid}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-2 text-xs font-medium text-zinc-100 transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <svg
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                strokeWidth={1.7}
                strokeLinecap="round"
                strokeLinejoin="round"
                className="h-3.5 w-3.5 text-zinc-300"
                aria-hidden="true"
              >
                <path d="M2.75 5.5A1.75 1.75 0 0 1 4.5 3.75h3.1l1.65 1.75h6.25a1.75 1.75 0 0 1 1.75 1.75v7.25a1.75 1.75 0 0 1-1.75 1.75H4.5a1.75 1.75 0 0 1-1.75-1.75V5.5Z" />
              </svg>
              <span>{openingDir ? "Açılıyor..." : "Klasörü Aç"}</span>
            </button>
          </div>
        </section>

        {/* Yönetilen Java Sürümleri */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex items-center justify-between gap-2">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Yönetilen Java Sürümleri
              </h2>
              <p className="text-[11px] text-zinc-500">
                Kerno tarafından <code className="font-mono">mc_data/runtimes/</code>{" "}
                altına izole kurulan resmi Mojang Java sürümleri.
              </p>
            </div>
            {managedRuntimes.length > 0 && (
              <span className="shrink-0 font-mono text-[11px] text-zinc-400">
                {managedRuntimes.length} kurulum
              </span>
            )}
          </div>

          {loadingRuntimes ? (
            <p className="text-xs text-zinc-500">
              Yönetilen Java sürümleri taranıyor...
            </p>
          ) : managedRuntimes.length === 0 ? (
            <p className="rounded-lg border border-zinc-800/80 bg-zinc-950/60 px-3 py-2.5 text-xs text-zinc-500">
              Henüz Kerno tarafından kurulmuş izole bir Java sürümü yok.
            </p>
          ) : (
            <div className="space-y-2">
              {managedRuntimes.map((rt) => {
                const isConfirming = confirmDeleteComponent === rt.component;
                const isDeleting = deletingRuntime === rt.component;
                return (
                  <div
                    key={rt.component}
                    className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-zinc-800/90 bg-zinc-950/75 px-3 py-2"
                  >
                    <div className="flex min-w-0 items-center gap-2.5">
                      <span className="truncate font-mono text-xs font-medium text-zinc-200">
                        {rt.component}
                      </span>
                      {rt.major_version !== null ? (
                        <span className="shrink-0 rounded-full border border-emerald-800/70 bg-emerald-950/50 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                          Java {rt.major_version}
                        </span>
                      ) : (
                        <span className="shrink-0 rounded-full border border-amber-800/70 bg-amber-950/50 px-2 py-0.5 text-[10px] font-medium text-amber-300">
                          Eksik / Doğrulanamadı
                        </span>
                      )}
                      <span className="shrink-0 font-mono text-[11px] text-zinc-400">
                        {formatDiskMb(rt.size_bytes)}
                      </span>
                    </div>

                    <div className="flex items-center gap-1.5">
                      {isConfirming ? (
                        <>
                          <span className="text-[11px] text-red-300">
                            Silinsin mi?
                          </span>
                          <button
                            type="button"
                            disabled={busy || gameRunning || isDeleting}
                            onClick={() => void handleConfirmDelete(rt.component)}
                            className="rounded-md border border-red-700/80 bg-red-900/60 px-2.5 py-1 text-[11px] font-semibold text-red-100 transition hover:bg-red-800/80 disabled:cursor-not-allowed disabled:opacity-45"
                          >
                            Onayla
                          </button>
                          <button
                            type="button"
                            disabled={isDeleting}
                            onClick={() => setConfirmDeleteComponent(null)}
                            className="rounded-md border border-zinc-700 bg-zinc-800 px-2 py-1 text-[11px] text-zinc-300 transition hover:bg-zinc-700"
                          >
                            Vazgeç
                          </button>
                        </>
                      ) : (
                        <button
                          type="button"
                          disabled={busy || gameRunning || Boolean(deletingRuntime)}
                          title={
                            gameRunning
                              ? "Oyun çalışırken Java sürümü silinemez"
                              : `${rt.component} klasörünü sil`
                          }
                          onClick={() => setConfirmDeleteComponent(rt.component)}
                          className="rounded-md border border-red-900/70 bg-red-950/40 px-2.5 py-1 text-[11px] font-medium text-red-300 transition hover:border-red-700/80 hover:bg-red-900/50 disabled:cursor-not-allowed disabled:opacity-45"
                        >
                          {isDeleting ? "Siliniyor..." : "Sil"}
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </section>

        {/* Manuel Güncelleme Denetle */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Uygulama Güncellemeleri
              </h2>
              <p className="text-[11px] text-zinc-500">
                Mevcut sürüm: <span className="font-mono text-zinc-300">v0.4.0</span> • Arka planda otomatik kontrol yapılmaz; yalnızca tıkladığınızda GitHub Releases sorgulanır.
              </p>
            </div>

            <button
              type="button"
              disabled={checkingUpdate}
              onClick={() => void onCheckForUpdates()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-zinc-700 bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <svg
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                strokeWidth={1.75}
                strokeLinecap="round"
                strokeLinejoin="round"
                className={`h-3.5 w-3.5 text-zinc-300 ${checkingUpdate ? "animate-spin" : ""}`}
                aria-hidden="true"
              >
                <path d="M16 10a6 6 0 1 1-1.55-4.02" />
                <path d="M16 4v2.75h-2.75" />
              </svg>
              <span>{checkingUpdate ? "Denetleniyor..." : "Güncelleme Denetle"}</span>
            </button>
          </div>

          {updateResult && (
            <div
              className={`rounded-lg border px-3 py-2.5 text-xs ${
                updateResult.status === "update_available"
                  ? "border-emerald-800/80 bg-emerald-950/45 text-emerald-200"
                  : updateResult.status === "up_to_date"
                    ? "border-zinc-700/80 bg-zinc-950/75 text-zinc-200"
                    : "border-amber-900/70 bg-amber-950/35 text-amber-200"
              }`}
            >
              <p className="leading-snug">{updateResult.message}</p>
              {updateResult.update_available && updateResult.release_url && (
                <div className="mt-2 flex flex-wrap items-center justify-between gap-2 border-t border-emerald-900/60 pt-2">
                  <span className="truncate font-mono text-[11px] text-emerald-300/90">
                    {updateResult.release_url}
                  </span>
                  <button
                    type="button"
                    onClick={() =>
                      void handleCopyReleaseUrl(updateResult.release_url!)
                    }
                    className="shrink-0 rounded-md border border-emerald-700/70 bg-emerald-900/50 px-2.5 py-1 text-[11px] font-medium text-emerald-100 transition hover:bg-emerald-800/60"
                  >
                    {copiedUrl ? "Kopyalandı" : "Bağlantıyı Kopyala"}
                  </button>
                </div>
              )}
            </div>
          )}
        </section>
      </div>

      {/* Kaydet Çubuğu */}
      <div className="flex shrink-0 items-center justify-between rounded-xl border border-zinc-800 bg-zinc-900/50 px-4 py-3">
        <span className="text-xs text-zinc-500">
          {!usernameValid
            ? "Kaydetmek için Oyna sekmesindeki kullanıcı adı geçerli olmalıdır."
            : "Ayarlar config.json dosyasına atomik olarak kaydedilir."}
        </span>

        <button
          type="submit"
          disabled={busy || !ramValid || !gameDirValid || !usernameValid}
          className="rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-50"
        >
          {saving ? "Kaydediliyor..." : "Ayarları Kaydet"}
        </button>
      </div>
    </form>
  );
}
