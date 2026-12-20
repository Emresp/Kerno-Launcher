import { useEffect, useRef } from "react";
import type { GameLogEvent } from "../types";

interface LogViewerProps {
  logs: GameLogEvent[];
  running: boolean;
  exitCode: number | null;
  hasExited: boolean;
  onClear: () => void;
}

export function LogViewer({
  logs,
  running,
  exitCode,
  hasExited,
  onClear,
}: LogViewerProps) {
  const bottomRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "auto" });
  }, [logs.length]);

  return (
    <section
      aria-label="Oyun konsol çıktısı"
      className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-xl border border-zinc-800 bg-zinc-950"
    >
      <div className="flex shrink-0 items-center justify-between border-b border-zinc-800 bg-zinc-900/80 px-4 py-2">
        <div className="flex items-center gap-2.5">
          <span className="text-xs font-medium text-zinc-200">
            Oyun Konsolu
          </span>

          {running ? (
            <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-800/80 bg-emerald-950/70 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
              <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-emerald-400" />
              Çalışıyor
            </span>
          ) : hasExited ? (
            <span
              className={`rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${
                exitCode === 0
                  ? "border-zinc-700 bg-zinc-800 text-zinc-300"
                  : "border-red-900/80 bg-red-950/70 text-red-300"
              }`}
            >
              Kapandı (Kod: {exitCode ?? "bilinmiyor"})
            </span>
          ) : (
            <span className="rounded-full border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-[11px] text-zinc-500">
              Beklemede
            </span>
          )}

          <span className="font-mono text-[11px] text-zinc-500">
            {logs.length} satır
          </span>
        </div>

        <button
          type="button"
          onClick={onClear}
          disabled={logs.length === 0}
          className="rounded-md border border-zinc-700/80 bg-zinc-900 px-2.5 py-0.5 text-[11px] text-zinc-300 transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-40"
        >
          Temizle
        </button>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto px-3.5 py-2.5 font-mono text-[11px] leading-relaxed">
        {logs.length === 0 ? (
          <p className="text-zinc-500">
            Oyun başlatıldığında canlı stdout ve stderr çıktıları burada
            görünecektir.
          </p>
        ) : (
          logs.map((entry, idx) => (
            <div
              key={idx}
              className={`whitespace-pre-wrap break-all ${
                entry.level === "stderr"
                  ? "text-red-400"
                  : entry.line.startsWith("[Kerno]")
                    ? "text-sky-400"
                    : "text-zinc-300"
              }`}
            >
              {entry.line || " "}
            </div>
          ))
        )}
        <div ref={bottomRef} />
      </div>
    </section>
  );
}
