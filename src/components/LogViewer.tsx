import { useEffect, useRef, useState } from "react";
import type { GameLogEvent } from "../types";

interface LogViewerProps {
  logs: GameLogEvent[];
  maxLines: number;
  running: boolean;
  exitCode: number | null;
  hasExited: boolean;
  onClear: () => void;
}

const ERROR_PATTERN = /(\/ERROR\]|\bERROR\b|\bFATAL\b|Exception:|Caused by:)/i;
const WARN_PATTERN = /(\/WARN\]|\bWARN\b|\bWARNING\b)/i;

function getLogLineClass(entry: GameLogEvent): string {
  if (entry.level === "stderr" || ERROR_PATTERN.test(entry.line)) {
    return "rounded-xs bg-red-950/30 px-1 text-red-300";
  }
  if (WARN_PATTERN.test(entry.line)) {
    return "rounded-xs bg-amber-950/25 px-1 text-amber-300";
  }
  if (entry.line.startsWith("[Kerno]")) {
    return "px-1 text-sky-400";
  }
  return "px-1 text-zinc-300";
}

export function LogViewer({
  logs,
  maxLines,
  running,
  exitCode,
  hasExited,
  onClear,
}: LogViewerProps) {
  const [autoScroll, setAutoScroll] = useState(true);
  const [copied, setCopied] = useState(false);
  const bottomRef = useRef<HTMLDivElement | null>(null);
  const copyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    if (autoScroll) {
      bottomRef.current?.scrollIntoView({ behavior: "auto" });
    }
  }, [logs.length, autoScroll]);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
    };
  }, []);

  const handleCopy = async () => {
    if (logs.length === 0) return;
    const text = logs.map((entry) => entry.line).join("\n");
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
      copyTimerRef.current = window.setTimeout(() => {
        setCopied(false);
        copyTimerRef.current = null;
      }, 1500);
    } catch {
      // Pano erişimi reddedilirse sessiz geç.
    }
  };

  return (
    <section
      aria-label="Oyun konsol çıktısı"
      className="flex min-h-0 flex-1 flex-col overflow-hidden rounded-xl border border-zinc-800 bg-zinc-950"
    >
      <div className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-zinc-800 bg-zinc-900/80 px-4 py-2.5">
        <div className="flex items-center gap-2.5">
          <span className="text-xs font-semibold text-zinc-200">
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
            {logs.length} / {maxLines} satır
          </span>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => setAutoScroll((prev) => !prev)}
            aria-pressed={autoScroll}
            className={`inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-[11px] font-medium transition ${
              autoScroll
                ? "border-emerald-800/70 bg-emerald-950/50 text-emerald-300"
                : "border-zinc-700/80 bg-zinc-900 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
            }`}
          >
            <svg
              viewBox="0 0 20 20"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className="h-3 w-3"
              aria-hidden="true"
            >
              <path d="M10 4v11" />
              <path d="m6 11 4 4 4-4" />
            </svg>
            <span>Otomatik Kaydır</span>
          </button>

          <button
            type="button"
            onClick={handleCopy}
            disabled={logs.length === 0}
            className="inline-flex items-center gap-1.5 rounded-md border border-zinc-700/80 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-300 transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-40"
          >
            <svg
              viewBox="0 0 20 20"
              fill="none"
              stroke="currentColor"
              strokeWidth={1.75}
              strokeLinecap="round"
              strokeLinejoin="round"
              className="h-3 w-3"
              aria-hidden="true"
            >
              <rect x="7" y="7" width="9" height="9" rx="1.5" />
              <path d="M4.5 13H4a1.5 1.5 0 0 1-1.5-1.5V4A1.5 1.5 0 0 1 4 2.5h7.5A1.5 1.5 0 0 1 13 4v.5" />
            </svg>
            <span>{copied ? "Kopyalandı" : "Kopyala"}</span>
          </button>

          <button
            type="button"
            onClick={onClear}
            disabled={logs.length === 0}
            className="rounded-md border border-zinc-700/80 bg-zinc-900 px-2.5 py-1 text-[11px] font-medium text-zinc-300 transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-40"
          >
            Temizle
          </button>
        </div>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto px-3 py-2.5 font-mono text-[11px] leading-relaxed">
        {logs.length === 0 ? (
          <p className="px-1 text-zinc-500">
            Oyun başlatıldığında canlı stdout ve stderr çıktıları burada
            görünecektir.
          </p>
        ) : (
          logs.map((entry, idx) => (
            <div
              key={idx}
              className={`whitespace-pre-wrap break-all ${getLogLineClass(entry)}`}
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
