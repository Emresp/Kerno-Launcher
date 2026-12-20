import logoUrl from "../assets/logo.png";
import type { TabId } from "../types";

interface SidebarProps {
  activeTab: TabId;
  gameRunning: boolean;
  onSelectTab: (tab: TabId) => void;
}

const NAV_ITEMS: Array<{ id: TabId; label: string }> = [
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
  onSelectTab,
}: SidebarProps) {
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
                v0.2.0
              </span>
            </div>
            <p className="truncate text-[11px] text-zinc-500">
              Minecraft Başlatıcı
            </p>
          </div>
        </div>

        {/* Sekme Menüsü */}
        <nav aria-label="Ana menü" className="space-y-1">
          {NAV_ITEMS.map((item) => {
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

      {/* Alt Bilgi */}
      <div className="border-t border-zinc-800/80 px-1.5 pt-3">
        <p className="text-[10px] text-zinc-500">Taşınabilir • Sıfır Telemetri</p>
      </div>
    </aside>
  );
}
