import { useCallback, useEffect, useState } from "react";
import { Header } from "./components/Header";
import { LogViewer } from "./components/LogViewer";
import { ProgressBar } from "./components/ProgressBar";
import { VersionSelect } from "./components/VersionSelect";
import {
  fetchVersions,
  installVersion,
  launchGame,
  loadConfig,
  onDownloadProgress,
  onGameExit,
  onGameLog,
  saveConfig,
} from "./services/tauri";
import type {
  Config,
  GameLogEvent,
  ProgressEvent,
  VersionSummary,
} from "./types";

const USERNAME_REGEX = /^[a-zA-Z0-9_]{3,16}$/;
const RAM_OPTIONS_MB = [1024, 2048, 3072, 4096, 6144, 8192, 12288, 16384];
const MAX_LOG_LINES = 2000;

interface StatusNotice {
  type: "success" | "error" | "info";
  message: string;
}

export default function App() {
  const [config, setConfig] = useState<Config | null>(null);
  const [versions, setVersions] = useState<VersionSummary[]>([]);
  const [loadingVersions, setLoadingVersions] = useState<boolean>(true);
  const [saving, setSaving] = useState<boolean>(false);
  const [installing, setInstalling] = useState<boolean>(false);
  const [launching, setLaunching] = useState<boolean>(false);
  const [gameRunning, setGameRunning] = useState<boolean>(false);
  const [gameHasExited, setGameHasExited] = useState<boolean>(false);
  const [gameExitCode, setGameExitCode] = useState<number | null>(null);
  const [logs, setLogs] = useState<GameLogEvent[]>([]);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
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
    const unlisteners: Array<() => void> = [];

    (async () => {
      try {
        unlisteners.push(
          await onDownloadProgress((event) => {
            if (active) {
              setProgress(event);
            }
          })
        );
        unlisteners.push(
          await onGameLog((event) => {
            if (active) {
              setLogs((prev) => {
                const next = [...prev, event];
                return next.length > MAX_LOG_LINES
                  ? next.slice(next.length - MAX_LOG_LINES)
                  : next;
              });
            }
          })
        );
        unlisteners.push(
          await onGameExit((event) => {
            if (active) {
              setGameRunning(false);
              setLaunching(false);
              setGameHasExited(true);
              setGameExitCode(event.code);

              if (event.code !== null && event.code !== 0) {
                setNotice({
                  type: "error",
                  message: `Oyun hata ile kapandı (çıkış kodu: ${event.code}). Ayrıntılar için aşağıdaki konsol çıktısını inceleyin.`,
                });
              } else {
                setNotice({
                  type: "info",
                  message: `Oyun kapatıldı (çıkış kodu: ${event.code ?? 0}).`,
                });
              }
            }
          })
        );
      } catch {
        // Tarayıcı önizlemesinde event dinleyici yoksa sessiz geç.
      }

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
      for (const unlisten of unlisteners) {
        unlisten();
      }
    };
  }, [handleFetchVersions]);

  const usernameValid = config ? USERNAME_REGEX.test(config.username) : false;
  const gameDirValid = config ? config.game_dir.trim().length > 0 : false;
  const busy = saving || installing || launching || gameRunning;

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!config || busy) return;

    if (!USERNAME_REGEX.test(config.username)) {
      setNotice({
        type: "error",
        message:
          "Kullanıcı adı 3-16 karakter olmalı ve yalnızca İngilizce harf, rakam veya alt çizgi (_) içermelidir.",
      });
      return;
    }

    if (!config.game_dir.trim()) {
      setNotice({
        type: "error",
        message: "İzole oyun dizini boş olamaz.",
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

  const handleInstall = async () => {
    if (!config || !config.selected_version || busy) return;

    if (!USERNAME_REGEX.test(config.username)) {
      setNotice({
        type: "error",
        message:
          "İndirme öncesi geçerli bir kullanıcı adı girin (3-16 karakter, a-z, A-Z, 0-9, _).",
      });
      return;
    }

    if (!config.game_dir.trim()) {
      setNotice({
        type: "error",
        message: "İzole oyun dizini boş olamaz.",
      });
      return;
    }

    const versionId = config.selected_version;
    setInstalling(true);
    setNotice(null);
    setProgress({
      stage: "manifest",
      current: 0,
      total: 0,
      file_name: `${versionId} hazırlanıyor...`,
    });

    try {
      await saveConfig(config);
      await installVersion(versionId);
      setNotice({
        type: "success",
        message: `Minecraft ${versionId} dosyaları başarıyla indirildi ve SHA-1 doğrulaması tamamlandı.`,
      });
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Sürüm indirilirken beklenmeyen bir hata oluştu.",
      });
    } finally {
      setInstalling(false);
    }
  };

  const handleLaunch = async () => {
    if (!config || !config.selected_version || busy) return;

    if (!USERNAME_REGEX.test(config.username)) {
      setNotice({
        type: "error",
        message:
          "Geçersiz kullanıcı adı: yalnızca 3-16 karakter arası İngilizce harf, rakam veya alt çizgi (_) kullanılabilir.",
      });
      return;
    }

    if (!config.game_dir.trim()) {
      setNotice({
        type: "error",
        message: "İzole oyun dizini boş olamaz.",
      });
      return;
    }

    const versionId = config.selected_version;
    setLaunching(true);
    setGameHasExited(false);
    setGameExitCode(null);
    setLogs([]);
    setNotice({
      type: "info",
      message: `Minecraft ${versionId} başlatılmaya hazırlanıyor...`,
    });

    try {
      await saveConfig(config);
      await launchGame(versionId);
      setGameRunning(true);
      setNotice({
        type: "success",
        message: `Minecraft ${versionId} başlatıldı. Canlı çıktı aşağıdaki konsoldan izlenebilir.`,
      });
    } catch (err) {
      setGameRunning(false);
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Oyun başlatılırken beklenmeyen bir hata oluştu.",
      });
    } finally {
      setLaunching(false);
    }
  };

  return (
    <main className="flex h-screen w-full flex-col overflow-hidden bg-zinc-950 px-6 py-4 text-zinc-100">
      <div className="mx-auto flex h-full w-full max-w-4xl flex-col gap-3.5">
        <Header />

        {notice && (
          <div
            role="status"
            className={`flex shrink-0 items-center justify-between gap-3 rounded-lg border px-3.5 py-2 text-xs ${
              notice.type === "error"
                ? "border-red-900/80 bg-red-950/60 text-red-200"
                : notice.type === "success"
                  ? "border-emerald-900/80 bg-emerald-950/60 text-emerald-200"
                  : "border-zinc-800 bg-zinc-900 text-zinc-200"
            }`}
          >
            <span className="leading-snug">{notice.message}</span>
            <button
              type="button"
              onClick={() => setNotice(null)}
              aria-label="Bildirimi kapat"
              className="shrink-0 rounded px-1.5 py-0.5 text-[11px] opacity-70 transition hover:bg-white/10 hover:opacity-100"
            >
              ✕
            </button>
          </div>
        )}

        {config ? (
          <>
            <form
              onSubmit={handleSave}
              className="shrink-0 space-y-3.5 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4"
            >
              <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
                {/* Kullanıcı Adı */}
                <div className="space-y-1">
                  <div className="flex items-center justify-between">
                    <label
                      htmlFor="username"
                      className="text-xs font-medium text-zinc-300"
                    >
                      Kullanıcı Adı
                    </label>
                    {!usernameValid && (
                      <span className="text-[11px] text-red-400">
                        3-16 karakter (a-z, 0-9, _)
                      </span>
                    )}
                  </div>
                  <input
                    id="username"
                    type="text"
                    value={config.username}
                    maxLength={16}
                    disabled={busy}
                    onChange={(e) =>
                      setConfig({ ...config, username: e.target.value })
                    }
                    placeholder="Player"
                    className={`w-full rounded-lg border bg-zinc-950/90 px-3 py-1.5 text-sm text-zinc-100 outline-none transition disabled:cursor-not-allowed disabled:opacity-60 ${
                      usernameValid
                        ? "border-zinc-800 focus:border-emerald-500"
                        : "border-red-700 focus:border-red-500"
                    }`}
                  />
                </div>

                {/* RAM Limiti */}
                <div className="space-y-1">
                  <div className="flex items-center justify-between">
                    <label
                      htmlFor="ram-select"
                      className="text-xs font-medium text-zinc-300"
                    >
                      Bellek (RAM) Limiti
                    </label>
                    <span className="font-mono text-[11px] text-zinc-400">
                      {(config.ram_mb / 1024).toFixed(1)} GB ({config.ram_mb} MB)
                    </span>
                  </div>
                  <select
                    id="ram-select"
                    value={config.ram_mb}
                    disabled={busy}
                    onChange={(e) =>
                      setConfig({ ...config, ram_mb: Number(e.target.value) })
                    }
                    className="w-full rounded-lg border border-zinc-800 bg-zinc-950/90 px-3 py-1.5 text-sm text-zinc-100 outline-none transition focus:border-emerald-500 disabled:cursor-not-allowed disabled:opacity-60"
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
                  disabled={busy}
                  onChange={(versionId) =>
                    setConfig({ ...config, selected_version: versionId })
                  }
                  onRefresh={handleFetchVersions}
                />

                {/* İzole Oyun Dizini */}
                <div className="space-y-1">
                  <div className="flex items-center justify-between">
                    <label
                      htmlFor="game-dir"
                      className="text-xs font-medium text-zinc-300"
                    >
                      İzole Oyun Dizini
                    </label>
                    {!gameDirValid && (
                      <span className="text-[11px] text-red-400">
                        Boş olamaz
                      </span>
                    )}
                  </div>
                  <input
                    id="game-dir"
                    type="text"
                    value={config.game_dir}
                    disabled={busy}
                    onChange={(e) =>
                      setConfig({ ...config, game_dir: e.target.value })
                    }
                    className={`w-full rounded-lg border bg-zinc-950/90 px-3 py-1.5 font-mono text-xs text-zinc-300 outline-none transition disabled:cursor-not-allowed disabled:opacity-60 ${
                      gameDirValid
                        ? "border-zinc-800 focus:border-emerald-500"
                        : "border-red-700 focus:border-red-500"
                    }`}
                  />
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-2.5 border-t border-zinc-800/80 pt-3">
                <span className="text-xs text-zinc-500">
                  {versions.length > 0
                    ? `${versions.length} kararlı sürüm listelendi`
                    : config.selected_version
                      ? `Çevrimdışı mod — kayıtlı sürüm: ${config.selected_version}`
                      : "Çevrimdışı / Sürüm listesi yok"}
                </span>

                <div className="flex flex-wrap items-center gap-2">
                  <button
                    type="submit"
                    disabled={busy || !usernameValid || !gameDirValid}
                    className="rounded-lg border border-zinc-700 bg-zinc-800 px-3.5 py-1.5 text-xs font-medium text-zinc-100 transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {saving ? "Kaydediliyor..." : "Ayarları Kaydet"}
                  </button>

                  <button
                    type="button"
                    onClick={handleInstall}
                    disabled={
                      busy ||
                      !usernameValid ||
                      !gameDirValid ||
                      !config.selected_version
                    }
                    className="rounded-lg border border-sky-700/80 bg-sky-900/60 px-3.5 py-1.5 text-xs font-medium text-sky-100 transition hover:bg-sky-800/70 disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {installing ? "İndiriliyor..." : "Sürümü İndir / Kur"}
                  </button>

                  <button
                    type="button"
                    onClick={handleLaunch}
                    disabled={
                      busy ||
                      !usernameValid ||
                      !gameDirValid ||
                      !config.selected_version
                    }
                    className="rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    {launching
                      ? "Başlatılıyor..."
                      : gameRunning
                        ? "Oyun Çalışıyor"
                        : "Oyunu Başlat"}
                  </button>
                </div>
              </div>
            </form>

            <ProgressBar progress={progress} installing={installing} />

            <LogViewer
              logs={logs}
              running={gameRunning}
              exitCode={gameExitCode}
              hasExited={gameHasExited}
              onClear={() => {
                setLogs([]);
                if (!gameRunning) {
                  setGameHasExited(false);
                  setGameExitCode(null);
                }
              }}
            />
          </>
        ) : (
          <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-6 text-sm text-zinc-400">
            Ayarlar yükleniyor...
          </div>
        )}
      </div>
    </main>
  );
}
