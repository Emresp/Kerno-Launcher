import { useState } from "react";
import type { Config } from "../types";

interface SettingsViewProps {
  config: Config;
  busy: boolean;
  saving: boolean;
  usernameValid: boolean;
  onChangeConfig: (next: Config) => void;
  onSave: () => Promise<void>;
  onOpenGameDir: () => Promise<void>;
}

const RAM_PRESETS: Array<{ label: string; mb: number }> = [
  { label: "2 GB", mb: 2048 },
  { label: "4 GB", mb: 4096 },
  { label: "6 GB", mb: 6144 },
  { label: "8 GB", mb: 8192 },
];

const MIN_RAM_MB = 512;
const MAX_RAM_MB = 32768;

export function SettingsView({
  config,
  busy,
  saving,
  usernameValid,
  onChangeConfig,
  onSave,
  onOpenGameDir,
}: SettingsViewProps) {
  const isPreset = RAM_PRESETS.some((p) => p.mb === config.ram_mb);
  const [customMode, setCustomMode] = useState<boolean>(!isPreset);
  const [openingDir, setOpeningDir] = useState<boolean>(false);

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

  return (
    <form
      onSubmit={handleSubmit}
      className="flex min-h-0 flex-1 flex-col justify-between gap-4"
    >
      <div className="space-y-4">
        {/* Bellek (RAM) Ayarı */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Bellek (RAM) Limiti
              </h2>
              <p className="text-[11px] text-zinc-500">
                JVM başlangıç bellek üst sınırı (-Xmx)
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
              <label
                htmlFor="custom-ram-mb"
                className="text-xs text-zinc-400"
              >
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
        </section>

        {/* İzole Oyun Dizini */}
        <section className="space-y-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-xs font-semibold text-zinc-200">
                Oyun Dizini (mc_data)
              </h2>
              <p className="text-[11px] text-zinc-500">
                Sürümler, kayıtlı dünyalar ve varlıklar bu klasörde izole tutulur.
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
      </div>

      {/* Kaydet Çubuğu */}
      <div className="flex items-center justify-between rounded-xl border border-zinc-800 bg-zinc-900/50 px-4 py-3">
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
