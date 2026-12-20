import { useEffect, useMemo, useRef, useState } from "react";
import type { VersionSummary } from "../types";

interface VersionSelectProps {
  versions: VersionSummary[];
  installedVersions: string[];
  selectedVersion: string | null;
  loading: boolean;
  disabled: boolean;
  onChange: (versionId: string | null) => void;
  onRefresh: () => void;
}

export function VersionSelect({
  versions,
  installedVersions,
  selectedVersion,
  loading,
  disabled,
  onChange,
  onRefresh,
}: VersionSelectProps) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const containerRef = useRef<HTMLDivElement | null>(null);
  const searchInputRef = useRef<HTMLInputElement | null>(null);

  const installedSet = useMemo(
    () => new Set(installedVersions),
    [installedVersions]
  );

  // Manifest sırasına göre tüm benzersiz sürüm ID'leri (çevrimdışıysa yerel kurulu sürümler de dahil)
  const { installedList, otherList } = useMemo(() => {
    const normalizedQuery = query.trim().toLowerCase();
    const seen = new Set<string>();
    const orderedInstalled: string[] = [];
    const orderedOthers: string[] = [];

    for (const v of versions) {
      if (seen.has(v.id)) continue;
      seen.add(v.id);
      if (normalizedQuery && !v.id.toLowerCase().includes(normalizedQuery)) {
        continue;
      }
      if (installedSet.has(v.id)) {
        orderedInstalled.push(v.id);
      } else {
        orderedOthers.push(v.id);
      }
    }

    // Manifestte olmayan (ör. çevrimdışı modda) kurulu yerel sürümleri de üst listeye ekle
    for (const id of installedVersions) {
      if (seen.has(id)) continue;
      seen.add(id);
      if (normalizedQuery && !id.toLowerCase().includes(normalizedQuery)) {
        continue;
      }
      orderedInstalled.push(id);
    }

    return {
      installedList: orderedInstalled,
      otherList: orderedOthers,
    };
  }, [versions, installedVersions, installedSet, query]);

  useEffect(() => {
    if (!open) return;

    searchInputRef.current?.focus();

    const handleMouseDown = (e: MouseEvent) => {
      if (
        containerRef.current &&
        !containerRef.current.contains(e.target as Node)
      ) {
        setOpen(false);
      }
    };

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };

    document.addEventListener("mousedown", handleMouseDown);
    document.addEventListener("keydown", handleKeyDown, true);
    return () => {
      document.removeEventListener("mousedown", handleMouseDown);
      document.removeEventListener("keydown", handleKeyDown, true);
    };
  }, [open]);

  const totalAvailable = versions.length > 0 ? versions.length : installedVersions.length;
  const isSelectedInstalled = Boolean(
    selectedVersion && installedSet.has(selectedVersion)
  );
  const canOpen =
    !disabled && (totalAvailable > 0 || Boolean(selectedVersion));

  const handleSelect = (id: string) => {
    onChange(id);
    setOpen(false);
    setQuery("");
  };

  return (
    <div ref={containerRef} className="relative space-y-1.5">
      <div className="flex items-center justify-between">
        <label
          htmlFor="version-combobox"
          className="text-xs font-medium text-zinc-300"
        >
          Minecraft Sürümü
          {versions.length > 0 && (
            <span className="ml-1.5 font-normal text-zinc-500">
              ({versions.length} kararlı)
            </span>
          )}
        </label>

        <button
          type="button"
          onClick={onRefresh}
          disabled={loading || disabled}
          title="Sürüm listesini ve kurulu sürümleri yenile"
          className="inline-flex items-center gap-1 rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-[11px] text-zinc-300 transition hover:border-zinc-700 hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-45"
        >
          <svg
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth={1.75}
            strokeLinecap="round"
            strokeLinejoin="round"
            className={`h-3 w-3 ${loading ? "animate-spin" : ""}`}
            aria-hidden="true"
          >
            <path d="M16 10a6 6 0 1 1-1.55-4.02" />
            <path d="M16 4v2.75h-2.75" />
          </svg>
          <span>{loading ? "Yenileniyor" : "Yenile"}</span>
        </button>
      </div>

      {/* Seçici Tetikleyici */}
      <button
        id="version-combobox"
        type="button"
        role="combobox"
        aria-expanded={open}
        aria-haspopup="listbox"
        disabled={!canOpen}
        onClick={() => setOpen((prev) => !prev)}
        className="flex w-full items-center justify-between rounded-lg border border-zinc-800 bg-zinc-950/90 px-3 py-2 text-left text-sm text-zinc-100 outline-none transition hover:border-zinc-700 focus:border-emerald-500 disabled:cursor-not-allowed disabled:opacity-55"
      >
        <span className="flex min-w-0 items-center gap-2">
          {selectedVersion ? (
            <>
              <span className="truncate font-medium text-zinc-100">
                {selectedVersion}
              </span>
              {isSelectedInstalled && (
                <span className="shrink-0 rounded-full border border-emerald-800/70 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                  Kurulu
                </span>
              )}
            </>
          ) : (
            <span className="text-zinc-500">
              {loading ? "Sürümler yükleniyor..." : "Sürüm seçin..."}
            </span>
          )}
        </span>

        <svg
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.8}
          strokeLinecap="round"
          strokeLinejoin="round"
          className={`h-4 w-4 shrink-0 text-zinc-400 transition-transform ${
            open ? "rotate-180" : ""
          }`}
          aria-hidden="true"
        >
          <path d="m6 8 4 4 4-4" />
        </svg>
      </button>

      {/* Aranabilir Açılır Liste */}
      {open && (
        <div
          role="listbox"
          aria-label="Minecraft sürümleri"
          className="absolute left-0 right-0 z-30 mt-1 overflow-hidden rounded-xl border border-zinc-700/80 bg-zinc-900 shadow-2xl shadow-black/60"
        >
          <div className="flex items-center gap-2 border-b border-zinc-800 bg-zinc-950/70 px-3 py-2">
            <svg
              viewBox="0 0 20 20"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className="h-3.5 w-3.5 shrink-0 text-zinc-500"
              aria-hidden="true"
            >
              <circle cx="9" cy="9" r="5.5" />
              <path d="m13.5 13.5 3 3" />
            </svg>
            <input
              ref={searchInputRef}
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  const first = installedList[0] ?? otherList[0];
                  if (first) {
                    handleSelect(first);
                  }
                }
              }}
              placeholder="Sürüm ara... (ör. 1.21.4, 1.8.9)"
              className="w-full bg-transparent text-xs text-zinc-100 placeholder:text-zinc-500 focus:outline-none"
            />
            {query && (
              <button
                type="button"
                onClick={() => {
                  setQuery("");
                  searchInputRef.current?.focus();
                }}
                aria-label="Aramayı temizle"
                className="rounded px-1 text-xs text-zinc-500 hover:bg-zinc-800 hover:text-zinc-200"
              >
                ✕
              </button>
            )}
          </div>

          <div className="max-h-56 overflow-y-auto p-1.5">
            {installedList.length === 0 && otherList.length === 0 ? (
              <p className="px-3 py-4 text-center text-xs text-zinc-500">
                &ldquo;{query}&rdquo; ile eşleşen sürüm bulunamadı.
              </p>
            ) : (
              <>
                {installedList.length > 0 && (
                  <div className="mb-1.5">
                    <div className="px-2 py-1 text-[10px] font-semibold tracking-wider text-zinc-500 uppercase">
                      Kurulu Sürümler ({installedList.length})
                    </div>
                    {installedList.map((id) => {
                      const active = id === selectedVersion;
                      return (
                        <button
                          key={`installed-${id}`}
                          type="button"
                          role="option"
                          aria-selected={active}
                          onClick={() => handleSelect(id)}
                          className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs transition ${
                            active
                              ? "bg-emerald-950/60 font-semibold text-emerald-200"
                              : "text-zinc-200 hover:bg-zinc-800"
                          }`}
                        >
                          <span>{id}</span>
                          <span className="rounded-full border border-emerald-800/70 bg-emerald-950/60 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
                            Kurulu
                          </span>
                        </button>
                      );
                    })}
                  </div>
                )}

                {otherList.length > 0 && (
                  <div>
                    {installedList.length > 0 && (
                      <div className="mt-1 border-t border-zinc-800/80 px-2 pt-2 pb-1 text-[10px] font-semibold tracking-wider text-zinc-500 uppercase">
                        Diğer Kararlı Sürümler ({otherList.length})
                      </div>
                    )}
                    {otherList.map((id) => {
                      const active = id === selectedVersion;
                      return (
                        <button
                          key={id}
                          type="button"
                          role="option"
                          aria-selected={active}
                          onClick={() => handleSelect(id)}
                          className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs transition ${
                            active
                              ? "bg-zinc-800 font-semibold text-zinc-100"
                              : "text-zinc-300 hover:bg-zinc-800/70"
                          }`}
                        >
                          <span>{id}</span>
                          {active && (
                            <span className="text-[10px] text-emerald-400">
                              Seçili
                            </span>
                          )}
                        </button>
                      );
                    })}
                  </div>
                )}
              </>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
