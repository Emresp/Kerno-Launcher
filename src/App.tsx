import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { JavaInstallModal } from "./components/JavaInstallModal";
import { JavaStatusBadge } from "./components/JavaStatusBadge";
import { LogViewer } from "./components/LogViewer";
import { ProfileModal } from "./components/ProfileModal";
import { ProfilesView } from "./components/ProfilesView";
import { JavaRuntimeProgressBar, ProgressBar } from "./components/ProgressBar";
import { SettingsView } from "./components/SettingsView";
import { Sidebar } from "./components/Sidebar";
import {
  checkForUpdates,
  checkJavaForVersion,
  createProfile,
  deleteManagedRuntime,
  deleteProfile,
  fetchVersions,
  installJavaRuntime,
  installVersion,
  launchGame,
  listInstalledVersions,
  listManagedRuntimes,
  listProfiles,
  loadConfig,
  onDownloadProgress,
  onGameExit,
  onGameLog,
  onJavaRuntimeProgress,
  openGameDir,
  openProfileDir,
  saveConfig,
  updateProfile,
} from "./services/tauri";
import type {
  Config,
  GameLogEvent,
  JavaRuntimeProgressEvent,
  JavaVersionStatus,
  ManagedRuntimeInfo,
  Profile,
  ProgressEvent,
  TabId,
  UpdateCheckResult,
  VersionSummary,
} from "./types";

const USERNAME_REGEX = /^[a-zA-Z0-9_]{3,16}$/;
const MAX_LOG_LINES = 1500;

interface StatusNotice {
  type: "success" | "error" | "info";
  message: string;
}

function getUsernameError(username: string): string | null {
  if (USERNAME_REGEX.test(username)) return null;
  if (/[^\x00-\x7F]/.test(username)) {
    return "Türkçe karakter kullanılamaz (yalnızca a-z, A-Z, 0-9, _).";
  }
  if (/\s/.test(username)) {
    return "Kullanıcı adında boşluk kullanılamaz.";
  }
  if (username.length < 3 || username.length > 16) {
    return "Kullanıcı adı 3-16 karakter olmalıdır.";
  }
  return "Yalnızca İngilizce harf, rakam veya alt çizgi (_) kullanılabilir.";
}

export default function App() {
  const [activeTab, setActiveTab] = useState<TabId>("play");
  const [config, setConfig] = useState<Config | null>(null);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [profileModalOpen, setProfileModalOpen] = useState<boolean>(false);
  const [profileModalMode, setProfileModalMode] = useState<"create" | "edit">(
    "create"
  );
  const [editingProfile, setEditingProfile] = useState<Profile | null>(null);
  const [savingProfile, setSavingProfile] = useState<boolean>(false);
  const [deletingProfileId, setDeletingProfileId] = useState<string | null>(
    null
  );
  const [openingDirProfileId, setOpeningDirProfileId] = useState<string | null>(
    null
  );

  const [checkingUpdate, setCheckingUpdate] = useState<boolean>(false);
  const [updateResult, setUpdateResult] = useState<UpdateCheckResult | null>(
    null
  );

  const [versions, setVersions] = useState<VersionSummary[]>([]);
  const [installedVersions, setInstalledVersions] = useState<string[]>([]);
  const [loadingVersions, setLoadingVersions] = useState<boolean>(true);

  const [javaStatus, setJavaStatus] = useState<JavaVersionStatus | null>(null);
  const [checkingJava, setCheckingJava] = useState<boolean>(false);
  const [javaError, setJavaError] = useState<string | null>(null);
  const javaReqIdRef = useRef<number>(0);

  const [javaModalOpen, setJavaModalOpen] = useState<boolean>(false);
  const [installingJava, setInstallingJava] = useState<boolean>(false);
  const [javaProgress, setJavaProgress] =
    useState<JavaRuntimeProgressEvent | null>(null);

  const [managedRuntimes, setManagedRuntimes] = useState<ManagedRuntimeInfo[]>(
    []
  );
  const [loadingRuntimes, setLoadingRuntimes] = useState<boolean>(false);
  const [deletingRuntime, setDeletingRuntime] = useState<string | null>(null);

  const [saving, setSaving] = useState<boolean>(false);
  const [installing, setInstalling] = useState<boolean>(false);
  const [launching, setLaunching] = useState<boolean>(false);
  const [gameRunning, setGameRunning] = useState<boolean>(false);
  const [gameHasExited, setGameHasExited] = useState<boolean>(false);
  const [gameExitCode, setGameExitCode] = useState<number | null>(null);

  const [logs, setLogs] = useState<GameLogEvent[]>([]);
  const [progress, setProgress] = useState<ProgressEvent | null>(null);
  const [notice, setNotice] = useState<StatusNotice | null>(null);

  const refreshInstalledVersions = useCallback(async () => {
    try {
      const installed = await listInstalledVersions();
      setInstalledVersions(installed);
      return installed;
    } catch {
      return [] as string[];
    }
  }, []);

  const refreshProfiles = useCallback(async () => {
    try {
      const list = await listProfiles();
      setProfiles(list);
      return list;
    } catch {
      return [] as Profile[];
    }
  }, []);

  const refreshManagedRuntimes = useCallback(async () => {
    setLoadingRuntimes(true);
    try {
      const list = await listManagedRuntimes();
      setManagedRuntimes(list);
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Yönetilen Java sürümleri listelenirken bir hata oluştu.",
      });
    } finally {
      setLoadingRuntimes(false);
    }
  }, []);

  const handleFetchVersions = useCallback(async () => {
    setLoadingVersions(true);
    try {
      const [list, installed] = await Promise.all([
        fetchVersions(),
        refreshInstalledVersions(),
      ]);
      setVersions(list);
      const fallbackVersion = installed[0] ?? list[0]?.id ?? null;

      // Yalnızca ilk kurulumda henüz sürümü olmayan tek varsayılan profili otomatik doldur
      if (fallbackVersion) {
        setProfiles((prevProfiles) => {
          if (prevProfiles.length === 1 && !prevProfiles[0].version_id) {
            const first = prevProfiles[0];
            void updateProfile({
              id: first.id,
              name: first.name,
              version_id: fallbackVersion,
              memory_mb: first.memory_mb,
            }).catch(() => {});
            setConfig((prevCfg) =>
              prevCfg && prevCfg.active_profile_id === first.id
                ? { ...prevCfg, selected_version: fallbackVersion }
                : prevCfg
            );
            return [{ ...first, version_id: fallbackVersion }];
          }
          return prevProfiles;
        });
      }

      setNotice((prev) => (prev?.type === "error" ? null : prev));
    } catch (err) {
      await refreshInstalledVersions();
      const message =
        typeof err === "string"
          ? err
          : "Mojang sürüm listesi alınırken beklenmeyen bir hata oluştu.";
      setNotice({ type: "error", message });
    } finally {
      setLoadingVersions(false);
    }
  }, [refreshInstalledVersions]);

  const runJavaCheck = useCallback(
    async (versionId: string | null, forceRefresh = false) => {
      const reqId = ++javaReqIdRef.current;
      if (!versionId) {
        setJavaStatus(null);
        setJavaError(null);
        setCheckingJava(false);
        return;
      }

      setCheckingJava(true);
      setJavaError(null);
      try {
        const result = await checkJavaForVersion(versionId, forceRefresh);
        if (javaReqIdRef.current === reqId) {
          setJavaStatus(result);
        }
      } catch (err) {
        if (javaReqIdRef.current === reqId) {
          setJavaStatus(null);
          setJavaError(
            typeof err === "string"
              ? err
              : "Java gereksinimi doğrulanamadı."
          );
        }
      } finally {
        if (javaReqIdRef.current === reqId) {
          setCheckingJava(false);
        }
      }
    },
    []
  );

  // Uygulama açılışında tek seferlik dinleyici kaydı + sıralı config/profil + sürüm yükleme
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
          await onJavaRuntimeProgress((event) => {
            if (active) {
              setJavaProgress(event);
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
                  message: `Oyun hata ile kapandı (çıkış kodu: ${event.code}). Ayrıntılar için Konsol sekmesini inceleyin.`,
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
        // Önce config.json okunur/göç ettirilir, ardından profiller ve kurulu sürümler yüklenir
        const loaded = await loadConfig();
        const [installed, loadedProfiles] = await Promise.all([
          listInstalledVersions().catch(() => [] as string[]),
          listProfiles().catch(() => [] as Profile[]),
        ]);
        if (active) {
          const matchedProfile =
            loadedProfiles.find((p) => p.id === loaded.active_profile_id) ??
            loadedProfiles[0] ??
            null;
          const syncedConfig: Config = matchedProfile
            ? {
                ...loaded,
                active_profile_id: matchedProfile.id,
                selected_version: matchedProfile.version_id,
              }
            : loaded;

          setInstalledVersions(installed);
          setProfiles(loadedProfiles);
          setConfig(syncedConfig);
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

  const activeProfile = useMemo(() => {
    if (!config || profiles.length === 0) return null;
    return (
      profiles.find((p) => p.id === config.active_profile_id) ??
      profiles[0] ??
      null
    );
  }, [config, profiles]);

  const selectedVersion = activeProfile
    ? activeProfile.version_id
    : (config?.selected_version ?? null);
  const effectiveRamMb =
    activeProfile?.memory_mb ?? config?.ram_mb ?? 2048;

  // Aktif profilin sürümü değiştiğinde yalnızca tekil sürüm için Java kontrolü yap
  useEffect(() => {
    void runJavaCheck(selectedVersion, false);
  }, [selectedVersion, runJavaCheck]);

  // Yönetilen Java runtime listesi ve disk boyutu yalnızca Ayarlar sekmesi açıldığında hesaplanır
  useEffect(() => {
    if (activeTab === "settings" && config) {
      void refreshManagedRuntimes();
    }
  }, [activeTab, config !== null, refreshManagedRuntimes]);

  const installedSet = useMemo(
    () => new Set(installedVersions),
    [installedVersions]
  );

  const isSelectedInstalled = Boolean(
    selectedVersion && installedSet.has(selectedVersion)
  );

  const usernameError = config ? getUsernameError(config.username) : null;
  const usernameValid = config !== null && usernameError === null;
  const gameDirValid = config ? config.game_dir.trim().length > 0 : false;
  const busy =
    saving ||
    savingProfile ||
    Boolean(deletingProfileId) ||
    installing ||
    installingJava ||
    launching ||
    gameRunning;

  const persistConfigSilently = useCallback(async (next: Config) => {
    if (!USERNAME_REGEX.test(next.username) || !next.game_dir.trim()) {
      return;
    }
    try {
      await saveConfig(next);
    } catch {
      // Kullanıcı adı veya dizin geçersizse sessizce geç; kullanıcı kaydet/başlat anında görür.
    }
  }, []);

  const handleSelectProfile = useCallback(
    (profileId: string) => {
      if (!config || busy) return;
      const target = profiles.find((p) => p.id === profileId);
      if (!target) return;

      const nextConfig: Config = {
        ...config,
        active_profile_id: target.id,
        selected_version: target.version_id,
      };
      setConfig(nextConfig);
      setProgress(null);
      setJavaProgress(null);
      void persistConfigSilently(nextConfig);
    },
    [config, busy, profiles, persistConfigSilently]
  );

  const openCreateProfileModal = () => {
    setEditingProfile(null);
    setProfileModalMode("create");
    setProfileModalOpen(true);
  };

  const openEditProfileModal = (profile: Profile) => {
    setEditingProfile(profile);
    setProfileModalMode("edit");
    setProfileModalOpen(true);
  };

  const handleProfileModalSubmit = async (values: {
    id?: string;
    name: string;
    version_id: string | null;
    memory_mb: number | null;
  }) => {
    if (!config || busy) return;
    setSavingProfile(true);
    setNotice(null);

    try {
      if (profileModalMode === "create") {
        const created = await createProfile({
          name: values.name,
          version_id: values.version_id,
          memory_mb: values.memory_mb,
        });

        const nextConfig: Config = {
          ...config,
          active_profile_id: created.id,
          selected_version: created.version_id,
        };
        // Önce yeni active_profile_id'yi diske yaz, ardından profil listesini senkronize et
        await persistConfigSilently(nextConfig);
        const freshList = await listProfiles().catch(() => [] as Profile[]);
        const nextProfiles = freshList.some((p) => p.id === created.id)
          ? freshList
          : [...(freshList.length > 0 ? freshList : profiles), created];

        setProfiles(nextProfiles);
        setConfig((prev) =>
          prev
            ? {
                ...prev,
                active_profile_id: created.id,
                selected_version: created.version_id,
              }
            : nextConfig
        );
        setProgress(null);
        setJavaProgress(null);
        setProfileModalOpen(false);
        setEditingProfile(null);
        setNotice({
          type: "success",
          message: `"${created.name}" profili oluşturuldu ve aktif edildi.`,
        });
      } else if (values.id) {
        const updated = await updateProfile({
          id: values.id,
          name: values.name,
          version_id: values.version_id,
          memory_mb: values.memory_mb,
        });

        const freshList = await listProfiles().catch(() => [] as Profile[]);
        const nextProfiles = freshList.some((p) => p.id === updated.id)
          ? freshList
          : profiles.map((p) => (p.id === updated.id ? updated : p));

        setProfiles(nextProfiles);
        const isEditingActive =
          (activeProfile?.id ?? config.active_profile_id) === updated.id;
        if (isEditingActive) {
          const nextConfig: Config = {
            ...config,
            active_profile_id: updated.id,
            selected_version: updated.version_id,
          };
          setConfig((prev) =>
            prev
              ? {
                  ...prev,
                  active_profile_id: updated.id,
                  selected_version: updated.version_id,
                }
              : nextConfig
          );
          setProgress(null);
          setJavaProgress(null);
          await persistConfigSilently(nextConfig);
        }

        setProfileModalOpen(false);
        setEditingProfile(null);
        setNotice({
          type: "success",
          message: `"${updated.name}" profili güncellendi.`,
        });
      }
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Profil kaydedilirken bir hata oluştu.",
      });
    } finally {
      setSavingProfile(false);
    }
  };

  const handleDeleteProfile = async (profileId: string) => {
    if (!config || busy || profiles.length <= 1) return;
    const target = profiles.find((p) => p.id === profileId);
    if (!target) return;

    setDeletingProfileId(profileId);
    setNotice(null);

    const wasActive =
      (activeProfile?.id ?? config.active_profile_id) === profileId;

    try {
      await deleteProfile(profileId);
      const reloadedConfig = await loadConfig();
      const remaining = await listProfiles().catch(() =>
        profiles.filter((p) => p.id !== profileId)
      );
      setProfiles(remaining);
      setConfig((prev) => {
        const base = prev ?? reloadedConfig;
        const desiredId = wasActive
          ? reloadedConfig.active_profile_id
          : base.active_profile_id;
        const resolvedActive =
          remaining.find((p) => p.id === desiredId) ??
          remaining.find((p) => p.id === reloadedConfig.active_profile_id) ??
          remaining[0] ??
          null;
        if (!resolvedActive) {
          return {
            ...base,
            active_profile_id: reloadedConfig.active_profile_id,
            selected_version: reloadedConfig.selected_version,
          };
        }
        return {
          ...base,
          active_profile_id: resolvedActive.id,
          selected_version: resolvedActive.version_id,
        };
      });

      if (wasActive) {
        setProgress(null);
        setJavaProgress(null);
      }

      setNotice({
        type: "info",
        message: `"${target.name}" profili ve izole klasörü silindi.`,
      });
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Profil silinirken bir hata oluştu.",
      });
    } finally {
      setDeletingProfileId(null);
    }
  };

  const handleOpenProfileDir = async (profileId: string) => {
    if (openingDirProfileId) return;
    setOpeningDirProfileId(profileId);
    try {
      await openProfileDir(profileId);
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Profil klasörü dosya gezgininde açılamadı.",
      });
    } finally {
      setOpeningDirProfileId(null);
    }
  };

  const handleCheckForUpdates = async () => {
    if (checkingUpdate) return;
    setCheckingUpdate(true);
    try {
      const result = await checkForUpdates();
      setUpdateResult(result);
    } catch (err) {
      setUpdateResult({
        current_version: "0.4.0",
        latest_version: null,
        update_available: false,
        release_url: "https://github.com/Emresp/Kerno-Launcher/releases",
        release_name: null,
        status: "error",
        message:
          typeof err === "string"
            ? err
            : "Güncelleme denetlenirken beklenmeyen bir hata oluştu.",
      });
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleSaveSettings = async () => {
    if (!config || busy) return;

    const uErr = getUsernameError(config.username);
    if (uErr) {
      setNotice({ type: "error", message: uErr });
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
      const [, , loadedProfiles] = await Promise.all([
        refreshInstalledVersions(),
        refreshManagedRuntimes(),
        refreshProfiles(),
      ]);
      const matched =
        loadedProfiles.find((p) => p.id === config.active_profile_id) ??
        loadedProfiles[0] ??
        null;
      if (matched) {
        setConfig((prev) =>
          prev
            ? {
                ...prev,
                active_profile_id: matched.id,
                selected_version: matched.version_id,
              }
            : prev
        );
        await runJavaCheck(matched.version_id, false);
      } else {
        await runJavaCheck(selectedVersion, false);
      }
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

  const handleOpenGameDir = async () => {
    try {
      await openGameDir();
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Oyun klasörü dosya gezgininde açılamadı.",
      });
    }
  };

  const handleConfirmJavaInstall = async () => {
    if (!javaStatus || busy) return;

    const { required_component, required_major } = javaStatus;
    setJavaModalOpen(false);
    setInstallingJava(true);
    setProgress(null);
    setNotice(null);
    setJavaProgress({
      component: required_component,
      stage: "manifest",
      current_files: 0,
      total_files: 0,
      downloaded_bytes: 0,
      total_bytes: 0,
      percent: 0,
      file_name: `${required_component} manifesti hazırlanıyor...`,
    });

    try {
      const installed = await installJavaRuntime(required_component);
      await runJavaCheck(selectedVersion, false);
      setNotice({
        type: "success",
        message: `Java ${installed.major_version ?? required_major} (${installed.component}) resmi Mojang kaynaklarından kuruldu ve doğrulandı.`,
      });
    } catch (err) {
      setJavaProgress(null);
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : `Java ${required_major} kurulurken beklenmeyen bir hata oluştu.`,
      });
    } finally {
      setInstallingJava(false);
    }
  };

  const handleDeleteManagedRuntime = async (component: string) => {
    if (busy || gameRunning || deletingRuntime) return;

    setDeletingRuntime(component);
    setNotice(null);
    try {
      await deleteManagedRuntime(component);
      await Promise.all([
        refreshManagedRuntimes(),
        runJavaCheck(selectedVersion, false),
      ]);
      setNotice({
        type: "info",
        message: `Yönetilen Java sürümü (${component}) silindi.`,
      });
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Yönetilen Java sürümü silinirken bir hata oluştu.",
      });
    } finally {
      setDeletingRuntime(null);
    }
  };

  const handleVerifyOrInstall = async () => {
    if (!config || !selectedVersion || busy) return;

    const uErr = getUsernameError(config.username);
    if (uErr) {
      setNotice({ type: "error", message: uErr });
      return;
    }

    if (!config.game_dir.trim()) {
      setNotice({
        type: "error",
        message: "İzole oyun dizini boş olamaz.",
      });
      return;
    }

    const versionId = selectedVersion;
    const profileId = activeProfile?.id ?? config.active_profile_id;
    setInstalling(true);
    setJavaProgress(null);
    setNotice(null);
    setProgress({
      stage: "manifest",
      current: 0,
      total: 0,
      file_name: `${versionId} dosyaları doğrulanıyor...`,
    });

    try {
      await saveConfig({
        ...config,
        active_profile_id: profileId,
        selected_version: versionId,
      });
      await installVersion(versionId);
      await refreshInstalledVersions();
      await runJavaCheck(versionId, false);
      setNotice({
        type: "success",
        message: `Minecraft ${versionId} dosyaları SHA-1 ile doğrulandı ve hazır.`,
      });
    } catch (err) {
      setNotice({
        type: "error",
        message:
          typeof err === "string"
            ? err
            : "Sürüm doğrulanırken beklenmeyen bir hata oluştu.",
      });
    } finally {
      setInstalling(false);
    }
  };

  const handleLaunch = async () => {
    if (!config || !selectedVersion || busy) return;

    const uErr = getUsernameError(config.username);
    if (uErr) {
      setNotice({ type: "error", message: uErr });
      return;
    }

    if (!config.game_dir.trim()) {
      setNotice({
        type: "error",
        message: "İzole oyun dizini boş olamaz.",
      });
      return;
    }

    // Java eksik veya uyumsuzsa sessizce indirme başlatma; net Türkçe uyarı ver.
    if (javaStatus && !javaStatus.compatible) {
      setNotice({
        type: "error",
        message: `Bu Minecraft sürümü için Java ${javaStatus.required_major} gerekiyor ancak uygun Java bulunamadı. Lütfen yukarıdaki 'Java ${javaStatus.required_major} Kur' butonunu kullanarak kurun.`,
      });
      return;
    }

    const versionId = selectedVersion;
    const profileId = activeProfile?.id ?? config.active_profile_id;
    const needsDownload = !installedSet.has(versionId);
    setLaunching(true);
    setJavaProgress(null);
    setGameHasExited(false);
    setGameExitCode(null);
    setLogs([]);
    setProgress(
      needsDownload
        ? {
            stage: "manifest",
            current: 0,
            total: 0,
            file_name: `${versionId} indiriliyor...`,
          }
        : null
    );
    setNotice({
      type: "info",
      message: needsDownload
        ? `Minecraft ${versionId} indiriliyor ve başlatılmaya hazırlanıyor...`
        : `Minecraft ${versionId} başlatılıyor...`,
    });

    try {
      await saveConfig({
        ...config,
        active_profile_id: profileId,
        selected_version: versionId,
      });
      await launchGame(versionId, profileId);
      await refreshInstalledVersions();
      setGameRunning(true);
      setProgress(null);
      setNotice({
        type: "success",
        message: `Minecraft ${versionId} (${activeProfile?.name ?? "Varsayılan"}) başlatıldı. Canlı çıktı Konsol sekmesinden izlenebilir.`,
      });
    } catch (err) {
      setGameRunning(false);
      setProgress(null);
      await refreshInstalledVersions();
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

  const primaryActionLabel = launching
    ? isSelectedInstalled
      ? "Başlatılıyor..."
      : "İndiriliyor..."
    : gameRunning
      ? "Oyun Çalışıyor"
      : isSelectedInstalled
        ? "Oyunu Başlat"
        : "İndir ve Başlat";

  return (
    <div className="flex h-screen w-full overflow-hidden bg-zinc-950 text-zinc-100">
      <Sidebar
        activeTab={activeTab}
        gameRunning={gameRunning}
        busy={busy}
        profiles={profiles}
        activeProfile={activeProfile}
        onSelectTab={setActiveTab}
        onSelectProfile={handleSelectProfile}
      />

      <main className="flex min-w-0 flex-1 flex-col overflow-hidden px-6 py-5">
        <div className="mx-auto flex h-full w-full max-w-3xl flex-col gap-4">
          {/* Üst Sekme Başlığı */}
          <header className="flex shrink-0 items-center justify-between gap-3 border-b border-zinc-800/80 pb-3">
            <div className="min-w-0">
              <h1 className="text-base font-semibold tracking-tight text-zinc-100">
                {activeTab === "play"
                  ? "Oyna"
                  : activeTab === "profiles"
                    ? "Profiller"
                    : activeTab === "console"
                      ? "Konsol"
                      : "Ayarlar"}
              </h1>
              <p className="text-xs text-zinc-500">
                {activeTab === "play"
                  ? "Kullanıcı adınızı belirleyin ve aktif profilinizi tek tıkla başlatın."
                  : activeTab === "profiles"
                    ? "İzole dünyalar ve ayarlar için profillerinizi yönetin."
                    : activeTab === "console"
                      ? "Canlı JVM ve Minecraft çıktı akışı (en fazla 1.500 satır)."
                      : "Bellek limiti, oyun klasörü, yönetilen Java ve güncelleme kontrolü."}
              </p>
            </div>

            {config && activeTab === "play" && (
              <div className="hidden items-center gap-2 sm:flex">
                <span className="rounded-md border border-zinc-800 bg-zinc-900/80 px-2.5 py-1 font-mono text-[11px] text-zinc-400">
                  RAM: {(effectiveRamMb / 1024).toFixed(1)} GB
                  {activeProfile?.memory_mb !== null &&
                  activeProfile?.memory_mb !== undefined
                    ? " • Profil"
                    : ""}
                </span>
              </div>
            )}

            {config && activeTab === "profiles" && (
              <button
                type="button"
                disabled={busy}
                onClick={openCreateProfileModal}
                className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-emerald-600 px-3.5 py-1.5 text-xs font-semibold text-white transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-45"
              >
                <span>+ Yeni Profil</span>
              </button>
            )}
          </header>

          {/* Bildirim Çubuğu */}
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

          {!config ? (
            <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-6 text-sm text-zinc-400">
              Ayarlar yükleniyor...
            </div>
          ) : activeTab === "play" ? (
            <div className="flex min-h-0 flex-1 flex-col justify-between gap-4">
              {/* Sadeleştirilmiş Oyna Kartı: Kullanıcı Adı + Aktif Kurulum Özeti + Proaktif Java */}
              <section className="space-y-4 rounded-xl border border-zinc-800 bg-zinc-900/50 p-5">
                {/* Kullanıcı Adı */}
                <div className="space-y-1.5">
                  <div className="flex items-center justify-between gap-2">
                    <label
                      htmlFor="username"
                      className="text-xs font-medium text-zinc-300"
                    >
                      Kullanıcı Adı (Çevrimdışı Profil)
                    </label>
                    {usernameError ? (
                      <span className="text-[11px] text-red-400">
                        {usernameError}
                      </span>
                    ) : (
                      <span className="text-[11px] text-zinc-500">
                        {config.username.length}/16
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
                    onBlur={() => void persistConfigSilently(config)}
                    placeholder="Player"
                    className={`w-full rounded-lg border bg-zinc-950/90 px-3 py-2 text-sm text-zinc-100 outline-none transition disabled:cursor-not-allowed disabled:opacity-60 ${
                      usernameValid
                        ? "border-zinc-800 focus:border-emerald-500"
                        : "border-red-700 focus:border-red-500"
                    }`}
                  />
                </div>

                {/* Aktif Kurulum Özeti (Salt Okunur Tek Satır) */}
                <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-zinc-800/90 bg-zinc-950/70 px-3.5 py-2.5">
                  <div className="flex min-w-0 flex-wrap items-center gap-2 text-xs">
                    <span className="truncate font-medium text-zinc-100">
                      {activeProfile ? activeProfile.name : "Varsayılan"}
                    </span>
                    <span className="text-zinc-600" aria-hidden="true">
                      •
                    </span>
                    <span className="font-mono text-zinc-300">
                      {selectedVersion
                        ? `Minecraft ${selectedVersion}`
                        : "Sürüm seçilmedi"}
                    </span>
                    {selectedVersion &&
                      (isSelectedInstalled ? (
                        <span className="rounded-full border border-emerald-800/70 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                          Kurulu
                        </span>
                      ) : (
                        <span className="rounded-full border border-zinc-700/80 bg-zinc-900 px-2 py-0.5 text-[10px] font-medium text-zinc-400">
                          Kurulu Değil
                        </span>
                      ))}
                  </div>

                  <button
                    type="button"
                    onClick={() => setActiveTab("profiles")}
                    className="shrink-0 text-[11px] font-medium text-zinc-400 transition hover:text-emerald-300"
                  >
                    Profilleri Yönet
                  </button>
                </div>

                {/* Proaktif Java Durum Satırı */}
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-zinc-800/80 pt-3.5">
                  <JavaStatusBadge
                    versionId={selectedVersion}
                    status={javaStatus}
                    loading={checkingJava}
                    error={javaError}
                    disabled={busy}
                    installingJava={installingJava}
                    onRefresh={() => void runJavaCheck(selectedVersion, true)}
                    onRequestInstall={() => setJavaModalOpen(true)}
                  />

                  <span className="text-[11px] text-zinc-500">
                    {installedVersions.length > 0
                      ? `${installedVersions.length} kurulu sürüm`
                      : "Henüz kurulu sürüm yok"}
                  </span>
                </div>
              </section>

              {/* İlerleme Çubuğu ve Akıllı Başlatma Alanı */}
              <div className="space-y-3">
                <JavaRuntimeProgressBar
                  progress={javaProgress}
                  active={installingJava}
                />

                <ProgressBar
                  progress={progress}
                  active={installing || launching}
                />

                <section className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-zinc-800 bg-zinc-900/50 p-4">
                  <div className="min-w-0">
                    <p className="truncate text-xs font-medium text-zinc-200">
                      {activeProfile ? `${activeProfile.name} • ` : ""}
                      {selectedVersion
                        ? `Minecraft ${selectedVersion}`
                        : "Sürüm seçilmedi"}
                    </p>
                    <p className="text-[11px] text-zinc-500">
                      {!selectedVersion
                        ? "Başlatmak için Profiller sekmesinden bu profile bir sürüm seçin."
                        : isSelectedInstalled
                          ? "Yerel dosyalar mevcut — çevrimdışı başlatılmaya hazır."
                          : "Sürüm kurulu değil — tek tıkla indirilip başlatılacak."}
                    </p>
                  </div>

                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={handleVerifyOrInstall}
                      disabled={
                        busy ||
                        !usernameValid ||
                        !gameDirValid ||
                        !selectedVersion
                      }
                      title="Sürüm dosyalarını SHA-1 ile yeniden doğrula ve eksikleri onar"
                      className="inline-flex items-center gap-1.5 rounded-lg border border-zinc-700/80 bg-zinc-800/90 px-3 py-2 text-xs font-medium text-zinc-200 transition hover:bg-zinc-700 disabled:cursor-not-allowed disabled:opacity-45"
                    >
                      <svg
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth={1.75}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        className="h-3.5 w-3.5 text-zinc-300"
                        aria-hidden="true"
                      >
                        <path d="M10 2.75 4 5.25v4.5c0 3.7 2.55 6.95 6 7.75 3.45-.8 6-4.05 6-7.75v-4.5l-6-2.5Z" />
                        <path d="m7.5 10.25 1.75 1.75 3.5-3.75" />
                      </svg>
                      <span>{installing ? "Doğrulanıyor..." : "Doğrula"}</span>
                    </button>

                    <button
                      type="button"
                      onClick={handleLaunch}
                      disabled={
                        busy ||
                        !usernameValid ||
                        !gameDirValid ||
                        !selectedVersion
                      }
                      className="inline-flex items-center gap-2 rounded-lg bg-emerald-600 px-5 py-2 text-xs font-semibold text-white shadow-xs transition hover:bg-emerald-500 disabled:cursor-not-allowed disabled:opacity-45"
                    >
                      {isSelectedInstalled || gameRunning ? (
                        <svg
                          viewBox="0 0 20 20"
                          fill="currentColor"
                          className="h-3.5 w-3.5"
                          aria-hidden="true"
                        >
                          <path d="M6.3 3.7A1.25 1.25 0 0 0 4.5 4.8v10.4a1.25 1.25 0 0 0 1.8 1.1l9.9-5.2a1.25 1.25 0 0 0 0-2.2L6.3 3.7Z" />
                        </svg>
                      ) : (
                        <svg
                          viewBox="0 0 20 20"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth={1.85}
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          className="h-3.5 w-3.5"
                          aria-hidden="true"
                        >
                          <path d="M10 3.5v8.75" />
                          <path d="m6.5 9.25 3.5 3.5 3.5-3.5" />
                          <path d="M4 15.75h12" />
                        </svg>
                      )}
                      <span>{primaryActionLabel}</span>
                    </button>
                  </div>
                </section>
              </div>
            </div>
          ) : activeTab === "profiles" ? (
            <ProfilesView
              profiles={profiles}
              activeProfileId={activeProfile?.id ?? config.active_profile_id}
              installedVersions={installedVersions}
              busy={busy}
              gameRunning={gameRunning}
              deletingProfileId={deletingProfileId}
              openingDirProfileId={openingDirProfileId}
              onSelectProfile={handleSelectProfile}
              onEditProfile={openEditProfileModal}
              onOpenProfileDir={handleOpenProfileDir}
              onDeleteProfile={handleDeleteProfile}
            />
          ) : activeTab === "console" ? (
            /* Konsol sekmesi aktif değilken LogViewer DOM'a hiç render edilmez */
            <LogViewer
              logs={logs}
              maxLines={MAX_LOG_LINES}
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
          ) : (
            <SettingsView
              config={config}
              activeProfile={activeProfile}
              busy={busy}
              saving={saving}
              gameRunning={gameRunning}
              usernameValid={usernameValid}
              managedRuntimes={managedRuntimes}
              loadingRuntimes={loadingRuntimes}
              deletingRuntime={deletingRuntime}
              checkingUpdate={checkingUpdate}
              updateResult={updateResult}
              onChangeConfig={setConfig}
              onSave={handleSaveSettings}
              onOpenGameDir={handleOpenGameDir}
              onDeleteRuntime={handleDeleteManagedRuntime}
              onCheckForUpdates={handleCheckForUpdates}
            />
          )}
        </div>
      </main>

      {/* Profil Oluşturma / Düzenleme Penceresi (Tek Aranabilir Sürüm Seçici) */}
      {config && (
        <ProfileModal
          open={profileModalOpen}
          mode={profileModalMode}
          initialProfile={profileModalMode === "edit" ? editingProfile : null}
          defaultVersionId={selectedVersion}
          defaultRamMb={config.ram_mb}
          versions={versions}
          installedVersions={installedVersions}
          loadingVersions={loadingVersions}
          submitting={savingProfile}
          onRefreshVersions={() => void handleFetchVersions()}
          onSubmit={handleProfileModalSubmit}
          onCancel={() => {
            setProfileModalOpen(false);
            setEditingProfile(null);
          }}
        />
      )}

      {/* Resmi Mojang Java Kurulum Onay Penceresi */}
      {selectedVersion && javaStatus && (
        <JavaInstallModal
          open={javaModalOpen}
          versionId={selectedVersion}
          requiredMajor={javaStatus.required_major}
          component={javaStatus.required_component}
          onConfirm={() => void handleConfirmJavaInstall()}
          onCancel={() => setJavaModalOpen(false)}
        />
      )}
    </div>
  );
}
