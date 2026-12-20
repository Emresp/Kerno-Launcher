import { useEffect, useRef, useState } from "react";
import logoUrl from "../assets/logo.png";
import type { Profile, TabId } from "../types";

interface SidebarProps {
  activeTab: TabId;
  gameRunning: boolean;
  busy: boolean;
  profiles: Profile[];
  activeProfile: Profile | null;
  onSelectTab: (tab: TabId) => void;
  onSelectProfile: (profileId: string) => void;
}

const PRIMARY_NAV_ITEMS: Array<{ id: TabId; label: string }> = [
  { id: "play", label: "Oyna" },
  { id: "console", label: "Konsol" },
  { id: "settings", label: "Ayarlar" },
];

function NavIcon({ id, active }: { id: TabId; active: boolean }) {
  const colorClass = active ? "text-emerald-400" : "text-zinc-400";

  if (id === "play") {
    return (
      <svg
        viewBox="0 0 20 20"
        fill="currentColor"
        className={`h-4 w-4 shrink-0 ${colorClass}`}
        aria-hidden="true"
      >
        <path d="M6.3 3.7A1.25 1.25 0 0 0 4.5 4.8v10.4a1.25 1.25 0 0 0 1.8 1.1l9.9-5.2a1.25 1.25 0 0 0 0-2.2L6.3 3.7Z" />
      </svg>
    );
  }

  if (id === "profiles") {
    return (
      <svg
        viewBox="0 0 20 20"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.7}
        strokeLinecap="round"
        strokeLinejoin="round"
        className={`h-4 w-4 shrink-0 ${colorClass}`}
        aria-hidden="true"
      >
        <rect x="3" y="3.5" width="6" height="6" rx="1.4" />
        <rect x="11" y="3.5" width="6" height="6" rx="1.4" />
        <rect x="3" y="11" width="6" height="6" rx="1.4" />
        <rect x="11" y="11" width="6" height="6" rx="1.4" />
      </svg>
    );
  }

  if (id === "console") {
    return (
      <svg
        viewBox="0 0 20 20"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.7}
        strokeLinecap="round"
        strokeLinejoin="round"
        className={`h-4 w-4 shrink-0 ${colorClass}`}
        aria-hidden="true"
      >
        <rect x="2.75" y="3.75" width="14.5" height="12.5" rx="2.25" />
        <path d="m6.5 8 2.5 2-2.5 2" />
        <path d="M11 12.25h2.75" />
      </svg>
    );
  }

  return (
    <svg
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.7}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={`h-4 w-4 shrink-0 ${colorClass}`}
      aria-hidden="true"
    >
      <path d="M3.5 6h13M3.5 10h13M3.5 14h13" />
      <circle cx="7" cy="6" r="1.5" fill="currentColor" stroke="none" />
      <circle cx="13" cy="10" r="1.5" fill="currentColor" stroke="none" />
      <circle cx="8.5" cy="14" r="1.5" fill="currentColor" stroke="none" />
    </svg>
  );
}

export function Sidebar({
  activeTab,
  gameRunning,
  busy,
  profiles,
  activeProfile,
  onSelectTab,
  onSelectProfile,
}: SidebarProps) {
  const [switcherOpen, setSwitcherOpen] = useState(false);
  const switcherRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!switcherOpen) return;

    const handleMouseDown = (e: MouseEvent) => {
      if (
        switcherRef.current &&
        !switcherRef.current.contains(e.target as Node)
      ) {
        setSwitcherOpen(false);
      }
    };

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setSwitcherOpen(false);
      }
    };

    document.addEventListener("mousedown", handleMouseDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("mousedown", handleMouseDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [switcherOpen]);

  useEffect(() => {
    if (busy) {
      setSwitcherOpen(false);
    }
  }, [busy]);

  const profilesActive = activeTab === "profiles";

  return (
    <aside className="flex w-48 shrink-0 flex-col justify-between border-r border-zinc-800/80 bg-zinc-900/55 px-3 py-4 select-none">
      <div className="space-y-6">
        {/* Marka / Logo */}
        <div className="flex items-center gap-2.5 px-1.5">
          <img
            src={logoUrl}
            alt="Kerno Logo"
            width={36}
            height={36}
            className="h-9 w-9 shrink-0 rounded-xl shadow-sm"
            draggable={false}
          />
          <div className="min-w-0">
            <div className="flex items-center gap-1.5">
              <span className="truncate text-sm font-semibold tracking-tight text-zinc-100">
                Kerno
              </span>
              <span className="rounded bg-zinc-800 px-1.5 py-0.5 font-mono text-[10px] font-medium text-zinc-400">
                v0.4.0
              </span>
            </div>
            <p className="truncate text-[11px] text-zinc-500">
              Minecraft Başlatıcı
            </p>
          </div>
        </div>

        {/* Üst Sekme Menüsü: Oyna, Konsol, Ayarlar */}
        <nav aria-label="Ana menü" className="space-y-1">
          {PRIMARY_NAV_ITEMS.map((item) => {
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onSelectTab(item.id)}
                aria-current={active ? "page" : undefined}
                className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-left text-xs font-medium transition ${
                  active
                    ? "bg-zinc-800/90 text-zinc-100 shadow-xs ring-1 ring-zinc-700/70"
                    : "text-zinc-400 hover:bg-zinc-800/45 hover:text-zinc-200"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  <NavIcon id={item.id} active={active} />
                  <span>{item.label}</span>
                </span>

                {item.id === "console" && gameRunning && (
                  <span
                    title="Oyun çalışıyor"
                    className="h-2 w-2 rounded-full bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.75)]"
                  />
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Alt Profil Bloğu + Alt Bilgi */}
      <div className="space-y-2.5">
        <div className="space-y-1.5 border-t border-zinc-800/80 pt-3">
          {/* Hızlı Profil Değiştirici */}
          <div ref={switcherRef} className="relative">
            <button
              type="button"
              role="combobox"
              aria-expanded={switcherOpen}
              aria-haspopup="listbox"
              aria-label="Hızlı profil değiştirici"
              disabled={busy || profiles.length === 0}
              onClick={() => setSwitcherOpen((prev) => !prev)}
              title={
                activeProfile
                  ? `${activeProfile.name}${activeProfile.version_id ? ` • ${activeProfile.version_id}` : ""}`
                  : "Profil seç"
              }
              className="flex w-full items-center justify-between gap-1.5 rounded-lg border border-zinc-800 bg-zinc-950/85 px-2.5 py-2 text-left transition hover:border-zinc-700 hover:bg-zinc-900/90 disabled:cursor-not-allowed disabled:opacity-55"
            >
              <div className="min-w-0 flex-1">
                <p className="truncate text-[11px] font-medium text-zinc-100">
                  {activeProfile ? activeProfile.name : "Profil yok"}
                </p>
                <p className="truncate font-mono text-[10px] text-zinc-500">
                  {activeProfile?.version_id ?? "Sürüm seçilmedi"}
                </p>
              </div>
              <svg
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                strokeWidth={1.8}
                strokeLinecap="round"
                strokeLinejoin="round"
                className={`h-3.5 w-3.5 shrink-0 text-zinc-500 transition-transform ${
                  switcherOpen ? "rotate-180" : ""
                }`}
                aria-hidden="true"
              >
                <path d="m6 12 4-4 4 4" />
              </svg>
            </button>

            {switcherOpen && profiles.length > 0 && (
              <div
                role="listbox"
                aria-label="Profiller"
                className="absolute right-0 bottom-full left-0 z-40 mb-1.5 max-h-52 overflow-y-auto rounded-xl border border-zinc-700/80 bg-zinc-900 p-1 shadow-2xl shadow-black/70"
              >
                {profiles.map((p) => {
                  const isActive = p.id === activeProfile?.id;
                  return (
                    <button
                      key={p.id}
                      type="button"
                      role="option"
                      aria-selected={isActive}
                      onClick={() => {
                        onSelectProfile(p.id);
                        setSwitcherOpen(false);
                      }}
                      className={`flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1.5 text-left transition ${
                        isActive
                          ? "bg-emerald-950/60 text-emerald-200"
                          : "text-zinc-300 hover:bg-zinc-800/80 hover:text-zinc-100"
                      }`}
                    >
                      <div className="min-w-0 flex-1">
                        <p className="truncate text-[11px] font-medium">
                          {p.name}
                        </p>
                        <p className="truncate font-mono text-[10px] text-zinc-500">
                          {p.version_id ?? "Sürüm yok"}
                        </p>
                      </div>
                      {isActive && (
                        <span
                          className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400"
                          aria-hidden="true"
                        />
                      )}
                    </button>
                  );
                })}
              </div>
            )}
          </div>

          {/* Profiller Sekmesi */}
          <button
            type="button"
            onClick={() => onSelectTab("profiles")}
            aria-current={profilesActive ? "page" : undefined}
            className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-left text-xs font-medium transition ${
              profilesActive
                ? "bg-zinc-800/90 text-zinc-100 shadow-xs ring-1 ring-zinc-700/70"
                : "text-zinc-400 hover:bg-zinc-800/45 hover:text-zinc-200"
            }`}
          >
            <span className="flex items-center gap-2.5">
              <NavIcon id="profiles" active={profilesActive} />
              <span>Profiller</span>
            </span>
            {profiles.length > 0 && (
              <span className="font-mono text-[10px] text-zinc-500">
                {profiles.length}
              </span>
            )}
          </button>
        </div>

        {/* Alt Bilgi */}
        <div className="border-t border-zinc-800/80 px-1.5 pt-2.5">
          <p className="text-[10px] text-zinc-500">
            Taşınabilir • Sıfır Telemetri
          </p>
        </div>
      </div>
    </aside>
  );
}
