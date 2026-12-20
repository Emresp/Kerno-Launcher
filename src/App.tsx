import { useCallback, useEffect, useState } from "react";
import { Header } from "./components/Header";
import { VersionSelect } from "./components/VersionSelect";
import { fetchVersions, loadConfig, saveConfig } from "./services/tauri";
import type { Config, VersionSummary } from "./types";

const USERNAME_REGEX = /^[a-zA-Z0-9_]{3,16}$/;
const RAM_OPTIONS_MB = [1024, 2048, 3072, 4096, 6144, 8192, 12288, 16384];

interface StatusNotice {
  type: "success" | "error" | "info";
  message: string;
}

export default function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [versions, setVersions] = useState<VersionSummary[]>([]);
  const [loadingVersions, setLoadingVersions] = useState<boolean>(true);
  const [saving, setSaving] = useState<boolean>(false);
  const [notice, setNotice] = useState<StatusNotice | null>(null);

  const handleFetchVersions = useCallback(async () => {
    setLoadingVersions(true);
    try {
      const list = await fetchVersions();
      setVersions(list);
      setConfig((prev) => {
        if (!prev) return prev;
        if (!prev.selected_version && list.length > 0) {
          return { ...prev, selected_version: list[0].id };
        }
        return prev;
      });
      setNotice((prev) => (prev?.type === "error" ? null : prev));
    } catch (err) {
      const message =
        typeof err === "string"
          ? err
          : "Mojang sürüm listesi alınırken beklenmeyen bir hata oluştu.";
      setNotice({ type: "error", message });
    } finally {
      setLoadingVersions(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        const loaded = await loadConfig();
        if (active) {
          setConfig(loaded);
        }
      } catch (err) {
        if (active) {
          setNotice({
            type: "error",
            message:
              typeof err === "string"
                ? err
                : "Ayarlar yüklenirken bir hata oluştu.",
          });
        }
      }
      if (active) {
        await handleFetchVersions();
      }
    })();

    return () => {
      active = false;
    };
  }, [handleFetchVersions]);

  const usernameValid = config ? USERNAME_REGEX.test(config.username) : false;

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!config) return;

    if (!USERNAME_REGEX.test(config.username)) {
      setNotice({
        type: "error",
        message:
          "Kullanıcı adı 3-16 karakter olmalı ve yalnızca İngilizce harf, rakam veya alt çizgi (_) içermelidir.",
      });
      return;
    }

    setSaving(true);
    setNotice(null);
    try {
      await saveConfig(config);
      setNotice({
        type: "success",
        message: "Ayarlar başarıyla config.json dosyasına kaydedildi.",
      });
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Ayarlar kaydedilirken bir hata oluştu.",
      });
    } finally {
      setSaving(false);
    }
  };

  return (
    <main className="min-h-screen w-full bg-zinc-950 px-6 py-6 text-zinc-100">
      <div className="mx-auto flex max-w-2xl flex-col gap-6">
        <Header />

        {notice && (
          <div
            role="status"
            className={`rounded-lg border px-4 py-3 text-sm ${
              notice.type === "error"
                ? "border-red-900/80 bg-red-950/60 text-red-200"
                : notice.type === "success"
                  ? "border-emerald-900/80 bg-emerald-950/60 text-emerald-200"
                  : "border-zinc-800 bg-zinc-900 text-zinc-200"
            }`}
          >
            {notice.message}
          </div>
        )}

        {config ? (
          <form
            onSubmit={handleSave}
            className="space-y-5 rounded-xl border border-zinc-800 bg-zinc-900/50 p-5"
          >
            {/* Kullanıcı Adı */}
            <div className="space-y-1.5">
              <label
                htmlFor="username"
                className="text-sm font-medium text-zinc-200"
              >
                Kullanıcı Adı
              </label>
              <input
                id="username"
                type="text"
                value={config.username}
                maxLength={16}
                onChange={(e) =>
                  setConfig({ ...config, username: e.target.value })
                }
                placeholder="Player"
                className={`w-full rounded-lg border bg-zinc-900 px-3 py-2 text-sm text-zinc-100 outline-none transition ${
                  usernameValid
                    ? "border-zinc-800 focus:border-emerald-500"
                    : "border-red-700 focus:border-red-500"
                }`}
              />
              {!usernameValid && (
                <p className="text-xs text-red-400">
                  3-16 karakter arası; yalnızca İngilizce harf (a-z, A-Z), rakam
                  (0-9) ve alt çizgi (_) kullanın.
                </p>
              )}
            </div>

            {/* RAM Limiti */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between">
                <label
                  htmlFor="ram-select"
                  className="text-sm font-medium text-zinc-200"
                >
                  Bellek (RAM) Limiti
                </label>
                <span className="text-xs text-zinc-400">
                  {(config.ram_mb / 1024).toFixed(1)} GB ({config.ram_mb} MB)
                </span>
              </div>
              <select
                id="ram-select"
                value={config.ram_mb}
                onChange={(e) =>
                  setConfig({ ...config, ram_mb: Number(e.target.value) })
                }
                className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-100 outline-none transition focus:border-emerald-500"
              >
                {!RAM_OPTIONS_MB.includes(config.ram_mb) && (
                  <option value={config.ram_mb}>{config.ram_mb} MB</option>
                )}
                {RAM_OPTIONS_MB.map((mb) => (
                  <option key={mb} value={mb}>
                    {mb / 1024} GB ({mb} MB)
                  </option>
                ))}
              </select>
            </div>

            {/* Sürüm Listesi */}
            <VersionSelect
              versions={versions}
              selectedVersion={config.selected_version}
              loading={loadingVersions}
              onChange={(versionId) =>
                setConfig({ ...config, selected_version: versionId })
              }
              onRefresh={handleFetchVersions}
            />

            {/* İzole Oyun Dizini */}
            <div className="space-y-1.5">
              <label
                htmlFor="game-dir"
                className="text-sm font-medium text-zinc-200"
              >
                İzole Oyun Dizini
              </label>
              <input
                id="game-dir"
                type="text"
                value={config.game_dir}
                onChange={(e) =>
                  setConfig({ ...config, game_dir: e.target.value })
                }
                className="w-full rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 font-mono text-xs text-zinc-300 outline-none transition focus:border-emerald-500"
              />
            </div>

            <div className="flex items-center justify-between pt-2">
              <span className="text-xs text-zinc-500">
                {versions.length > 0
                  ? `${versions.length} kararlı sürüm listelendi`
                  : "Çevrimdışı / Sürüm listesi yok"}
              </span>
              <button
                type="submit"
                disabled={saving || !usernameValid}
                className="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {saving ? "Kaydediliyor..." : "Ayarları Kaydet"}
              </button>
            </div>
          </form>
        ) : (
          <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-6 text-sm text-zinc-400">
            Ayarlar yükleniyor...
          </div>
        )}
      </div>
    </main>
  );
}
