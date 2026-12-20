import { useEffect } from "react";

interface JavaInstallModalProps {
  open: boolean;
  versionId: string;
  requiredMajor: number;
  component: string;
  onConfirm: () => void;
  onCancel: () => void;
}

export function JavaInstallModal({
  open,
  versionId,
  requiredMajor,
  component,
  onConfirm,
  onCancel,
}: JavaInstallModalProps) {
  useEffect(() => {
    if (!open) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onCancel();
      }
    };

    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [open, onCancel]);

  if (!open) return null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="java-install-modal-title"
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-[2px]"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) {
          onCancel();
        }
      }}
    >
      <div className="w-full max-w-md overflow-hidden rounded-2xl border border-zinc-800 bg-zinc-900 shadow-2xl shadow-black/70">
        {/* Başlık */}
        <div className="flex items-start justify-between gap-3 border-b border-zinc-800/90 px-5 py-4">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl border border-amber-800/70 bg-amber-950/50 text-amber-300">
              <svg
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                strokeWidth={1.75}
                strokeLinecap="round"
                strokeLinejoin="round"
                className="h-4 w-4"
                aria-hidden="true"
              >
                <path d="M10 3.5v8.75" />
                <path d="m6.5 9.25 3.5 3.5 3.5-3.5" />
                <path d="M4 15.75h12" />
              </svg>
            </div>
            <div>
              <h2
                id="java-install-modal-title"
                className="text-sm font-semibold text-zinc-100"
              >
                Java {requiredMajor} Kurulumu
              </h2>
              <p className="font-mono text-[11px] text-zinc-400">
                Minecraft {versionId} • {component}
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onCancel}
            aria-label="Pencereyi kapat"
            className="rounded-md px-1.5 py-0.5 text-xs text-zinc-400 transition hover:bg-zinc-800 hover:text-zinc-200"
          >
            ✕
          </button>
        </div>

        {/* Bilgilendirme İçeriği */}
        <div className="space-y-3 px-5 py-4 text-xs leading-relaxed text-zinc-300">
          <div className="rounded-xl border border-amber-900/60 bg-amber-950/30 px-3.5 py-2.5 text-amber-200">
            Seçili Minecraft sürümü (<span className="font-semibold">{versionId}</span>) için{" "}
            <span className="font-semibold">Java {requiredMajor}</span> gereklidir;{" "}
            <span className="font-semibold">Java olmadan oyun çalışmaz.</span>
          </div>

          <ul className="space-y-2.5 text-zinc-300">
            <li className="flex items-start gap-2.5">
              <span className="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400" />
              <span>
                Dosyalar doğrudan{" "}
                <strong className="font-medium text-zinc-100">
                  resmi Mojang kaynaklarından
                </strong>{" "}
                (<code className="rounded bg-zinc-800 px-1 py-0.5 font-mono text-[11px] text-zinc-200">piston-meta.mojang.com</code>{" "}
                /{" "}
                <code className="rounded bg-zinc-800 px-1 py-0.5 font-mono text-[11px] text-zinc-200">piston-data.mojang.com</code>
                ){" "}
                <strong className="font-medium text-zinc-100">
                  SHA-1 bütünlük doğrulamasıyla
                </strong>{" "}
                indirilecektir.
              </span>
            </li>

            <li className="flex items-start gap-2.5">
              <span className="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400" />
              <span>
                Sistem ayarlarına (
                <code className="font-mono text-[11px] text-zinc-200">PATH</code>,
                Kayıt Defteri,{" "}
                <code className="font-mono text-[11px] text-zinc-200">Program Files</code>)
                kesinlikle dokunulmaz.
              </span>
            </li>

            <li className="flex items-start gap-2.5">
              <span className="mt-1 h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400" />
              <span>
                Kurulum yalnızca taşınabilir{" "}
                <code className="rounded bg-zinc-800 px-1 py-0.5 font-mono text-[11px] text-zinc-200">
                  mc_data/runtimes/{component}
                </code>{" "}
                klasörüne izole yapılır ve istediğiniz zaman{" "}
                <strong className="font-medium text-zinc-100">Ayarlar</strong>{" "}
                sekmesinden silinebilir.
              </span>
            </li>
          </ul>
        </div>

        {/* Butonlar */}
        <div className="flex items-center justify-end gap-2 border-t border-zinc-800/90 bg-zinc-950/45 px-5 py-3.5">
          <button
            type="button"
            onClick={onCancel}
            className="rounded-lg border border-zinc-700 bg-zinc-800 px-4 py-1.5 text-xs font-medium text-zinc-200 transition hover:bg-zinc-700"
          >
            Vazgeç
          </button>
          <button
            type="button"
            onClick={onConfirm}
            className="rounded-lg bg-emerald-600 px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-emerald-500"
          >
            Onayla ve Kur
          </button>
        </div>
      </div>
    </div>
  );
}
