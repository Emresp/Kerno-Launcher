export function Header() {
  return (
    <header className="flex items-center justify-between border-b border-zinc-800 pb-4">
      <div>
        <h1 className="text-xl font-semibold tracking-tight text-zinc-100">
          Kerno
        </h1>
        <p className="text-xs text-zinc-400">
          Hafif, reklamsız ve sıfır telemetrili Minecraft başlatıcısı
        </p>
      </div>
      <span className="rounded-full border border-zinc-700 bg-zinc-900 px-3 py-1 text-xs font-medium text-zinc-300">
        Çevrimdışı Mod
      </span>
    </header>
  );
}
