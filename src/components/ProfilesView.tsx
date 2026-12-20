import { useMemo, useState } from "react";
import type { Profile } from "../types";

interface ProfilesViewProps {
  profiles: Profile[];
  activeProfileId: string | null;
  installedVersions: string[];
  busy: boolean;
  gameRunning: boolean;
  deletingProfileId: string | null;
  openingDirProfileId: string | null;
  onSelectProfile: (profileId: string) => void;
  onEditProfile: (profile: Profile) => void;
  onOpenProfileDir: (profileId: string) => Promise<void>;
  onDeleteProfile: (profileId: string) => Promise<void>;
}

export function ProfilesView({
  profiles,
  activeProfileId,
  installedVersions,
  busy,
  gameRunning,
  deletingProfileId,
  openingDirProfileId,
  onSelectProfile,
  onEditProfile,
  onOpenProfileDir,
  onDeleteProfile,
}: ProfilesViewProps) {
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);

  const installedSet = useMemo(
    () => new Set(installedVersions),
    [installedVersions]
  );

  const handleConfirmDelete = async (profileId: string) => {
    setConfirmDeleteId(null);
    await onDeleteProfile(profileId);
  };

  return (
    <div className="min-h-0 flex-1 overflow-y-auto pr-0.5">
      {profiles.length === 0 ? (
        <div className="rounded-xl border border-zinc-800 bg-zinc-900/50 p-6 text-center text-xs text-zinc-500">
          Henüz tanımlı profil bulunmuyor.
        </div>
      ) : (
        <div className="space-y-2.5">
          {profiles.map((profile) => {
            const isActive = profile.id === activeProfileId;
            const isInstalled = Boolean(
              profile.version_id && installedSet.has(profile.version_id)
            );
            const isConfirming = confirmDeleteId === profile.id;
            const isDeleting = deletingProfileId === profile.id;
            const isOpeningDir = openingDirProfileId === profile.id;
            const canDelete = !busy && !gameRunning && profiles.length > 1;

            return (
              <div
                key={profile.id}
                role="button"
                tabIndex={busy ? -1 : 0}
                aria-pressed={isActive}
                onClick={() => {
                  if (!busy && !isActive) {
                    setConfirmDeleteId(null);
                    onSelectProfile(profile.id);
                  }
                }}
                onKeyDown={(e) => {
                  if (
                    (e.key === "Enter" || e.key === " ") &&
                    !busy &&
                    !isActive
                  ) {
                    e.preventDefault();
                    setConfirmDeleteId(null);
                    onSelectProfile(profile.id);
                  }
                }}
                className={`rounded-xl border px-4 py-3.5 transition outline-none focus-visible:ring-1 focus-visible:ring-emerald-500 ${
                  isActive
                    ? "border-emerald-700/70 bg-emerald-950/20"
                    : "cursor-pointer border-zinc-800 bg-zinc-900/50 hover:border-zinc-700 hover:bg-zinc-900/80"
                }`}
              >
                <div className="flex items-center justify-between gap-3">
                  {/* Sol: Profil Bilgileri */}
                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex items-center gap-2">
                      <h2 className="truncate text-sm font-medium text-zinc-100">
                        {profile.name}
                      </h2>
                      {isActive && (
                        <span className="shrink-0 rounded-full border border-emerald-700/70 bg-emerald-950/70 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                          Aktif
                        </span>
                      )}
                    </div>

                    <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs text-zinc-400">
                      <span className="inline-flex items-center gap-1.5">
                        <span className="font-mono text-[11px] text-zinc-300">
                          {profile.version_id
                            ? `Minecraft ${profile.version_id}`
                            : "Sürüm seçilmedi"}
                        </span>
                        {isInstalled && (
                          <span className="rounded-full border border-emerald-800/70 bg-emerald-950/60 px-1.5 py-0.5 text-[10px] font-medium text-emerald-300">
                            Kurulu
                          </span>
                        )}
                      </span>

                      <span className="text-zinc-700" aria-hidden="true">
                        •
                      </span>

                      <span className="font-mono text-[11px] text-zinc-400">
                        {profile.memory_mb !== null
                          ? `Profil: ${(profile.memory_mb / 1024).toFixed(1)} GB`
                          : "Global"}
                      </span>
                    </div>
                  </div>

                  {/* Sağ: Kompakt İkon Aksiyonları */}
                  <div
                    className="flex shrink-0 items-center gap-1"
                    onClick={(e) => e.stopPropagation()}
                    onKeyDown={(e) => e.stopPropagation()}
                  >
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => {
                        setConfirmDeleteId(null);
                        onEditProfile(profile);
                      }}
                      title="Profili düzenle"
                      aria-label={`${profile.name} profilini düzenle`}
                      className="rounded-lg border border-transparent p-2 text-zinc-400 transition hover:border-zinc-700/80 hover:bg-zinc-800 hover:text-zinc-100 disabled:cursor-not-allowed disabled:opacity-40"
                    >
                      <svg
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth={1.7}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        className="h-3.5 w-3.5"
                        aria-hidden="true"
                      >
                        <path d="m13.5 3.5 3 3-8.75 8.75-3.5.75.75-3.5L13.5 3.5Z" />
                      </svg>
                    </button>

                    <button
                      type="button"
                      disabled={isOpeningDir}
                      onClick={() => void onOpenProfileDir(profile.id)}
                      title={`Klasörü aç (mc_data/instances/${profile.id})`}
                      aria-label={`${profile.name} profil klasörünü aç`}
                      className="rounded-lg border border-transparent p-2 text-zinc-400 transition hover:border-zinc-700/80 hover:bg-zinc-800 hover:text-zinc-100 disabled:cursor-not-allowed disabled:opacity-40"
                    >
                      <svg
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth={1.7}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        className="h-3.5 w-3.5"
                        aria-hidden="true"
                      >
                        <path d="M2.75 5.5A1.75 1.75 0 0 1 4.5 3.75h3.1l1.65 1.75h6.25a1.75 1.75 0 0 1 1.75 1.75v7.25a1.75 1.75 0 0 1-1.75 1.75H4.5a1.75 1.75 0 0 1-1.75-1.75V5.5Z" />
                      </svg>
                    </button>

                    <button
                      type="button"
                      disabled={!canDelete}
                      onClick={() =>
                        setConfirmDeleteId((prev) =>
                          prev === profile.id ? null : profile.id
                        )
                      }
                      title={
                        profiles.length <= 1
                          ? "Son profil silinemez"
                          : gameRunning
                            ? "Oyun çalışırken profil silinemez"
                            : "Profili sil"
                      }
                      aria-label={`${profile.name} profilini sil`}
                      className="rounded-lg border border-transparent p-2 text-zinc-400 transition hover:border-red-800/80 hover:bg-red-950/50 hover:text-red-300 disabled:cursor-not-allowed disabled:opacity-35 disabled:hover:border-transparent disabled:hover:bg-transparent disabled:hover:text-zinc-400"
                    >
                      <svg
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth={1.7}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        className="h-3.5 w-3.5"
                        aria-hidden="true"
                      >
                        <path d="M4.5 6h11M8 6V4.5a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1V6m-6 0 .6 9.25a1.25 1.25 0 0 0 1.25 1.15h4.3a1.25 1.25 0 0 0 1.25-1.15L14 6" />
                      </svg>
                    </button>
                  </div>
                </div>

                {/* Satır İçi Silme Onayı */}
                {isConfirming && canDelete && (
                  <div
                    onClick={(e) => e.stopPropagation()}
                    onKeyDown={(e) => e.stopPropagation()}
                    className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-red-900/70 bg-red-950/40 px-3 py-2 text-xs text-red-200"
                  >
                    <span>
                      <strong>{profile.name}</strong> profili ve{" "}
                      <code className="font-mono text-[11px]">
                        instances/{profile.id}
                      </code>{" "}
                      klasörü silinsin mi?
                    </span>
                    <div className="flex items-center gap-1.5">
                      <button
                        type="button"
                        disabled={isDeleting}
                        onClick={() => void handleConfirmDelete(profile.id)}
                        className="rounded-md border border-red-700/80 bg-red-900/70 px-2.5 py-1 text-[11px] font-semibold text-red-100 transition hover:bg-red-800"
                      >
                        {isDeleting ? "Siliniyor..." : "Evet, Sil"}
                      </button>
                      <button
                        type="button"
                        disabled={isDeleting}
                        onClick={() => setConfirmDeleteId(null)}
                        className="rounded-md border border-zinc-700 bg-zinc-800 px-2.5 py-1 text-[11px] text-zinc-200 transition hover:bg-zinc-700"
                      >
                        Vazgeç
                      </button>
                    </div>
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
