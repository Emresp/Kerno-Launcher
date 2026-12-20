export function Header() {
  return (
    <header className="flex shrink-0 items-center justify-between border-b border-zinc-800/90 pb-3">
      <div className="flex items-baseline gap-3">
        <h1 className="text-lg font-semibold tracking-tight text-zinc-100">
          Kerno
        </h1>
        <p className="text-xs text-zinc-400">
          Hafif, reklamsız ve sıfır telemetrili Minecraft başlatıcısı
        </p>
      </div>
      <div className="flex items-center gap-2">
        <span className="rounded-full border border-zinc-800 bg-zinc-900 px-2.5 py-0.5 text-[11px] font-medium text-zinc-400">
          Taşınabilir
        </span>
        <span className="rounded-full border border-emerald-900/70 bg-emerald-950/50 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
          Çevrimdışı Mod
        </span>
      </div>
    </header>
  );
}
