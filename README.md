# Kerno

**Kerno**, düşük bellek tüketimli, taşınabilir (portable), reklamsız, sıfır telemetrili ve açık kaynaklı çevrimdışı (offline) odaklı Minecraft başlatıcısıdır.

## Gizlilik ve Güvenlik İlkeleri
- **Sıfır Telemetri:** Hiçbir analitik, izleme veya kullanıcı verisi dışarıya gönderilmez.
- **Yalnızca Resmi Mojang Sunucuları:** Tüm indirme ve sürüm listesi istekleri yalnızca HTTPS üzerinden resmi Mojang alan adlarıyla sınırlıdır (`piston-meta.mojang.com`, `launchermeta.mojang.com`, `piston-data.mojang.com`, `libraries.minecraft.net`, `resources.download.minecraft.net`).
- **Güvenli Süreç Başlatma:** Sistem kabuğu (`cmd` / `powershell` / `sh`) üzerinden string birleştirme yapılmaz; tüm süreçler `std::process::Command` argüman dizisiyle başlatılır.
- **Zip Slip & Yol Güvenliği:** Native `.dll` çıkarmada Zip Slip koruması ve tüm dosya yollarında UTF-8 güvenli `PathBuf` kullanılır (Türkçe karakter ve boşluk içeren dizinlerle uyumludur).

## Özellikler
- **Tam Taşınabilirlik (Portable):** Üretilen `kerno.exe` herhangi bir klasöre taşındığında yanındaki `config.json` ve izole `mc_data/` diziniyle ek kurulum gerektirmeden çalışır.
- **Bozuk Ayar Koruması:** `config.json` bozulursa `config.json.bak` olarak yedeklenir ve uygulama çökmeden varsayılan ayarlarla açılır.
- **Dayanıklı Paralel İndirme Motoru:** `Semaphore` sınırlı (10 paralel) indirme, `.part` ile atomik yazma, akış halinde SHA-1 doğrulama ve üstel bekleme (*exponential backoff*) ile 3 kez yeniden deneme. Yarım kalan indirmeler kaldığı yerden devam eder.
- **Java Sürüm Tespiti:** Seçilen Minecraft sürümünün `javaVersion.majorVersion` gereksinimini okur; `JAVA_HOME`, `PATH` ve yaygın Windows JDK/JRE dizinlerinden uyumlu Java'yı otomatik seçer.
- **Çevrimdışı Kimlik ve Canlı Konsol:** Standart `OfflinePlayer:<username>` MD5 → UUID v3 üretimi, kullanıcı adı doğrulaması (`^[a-zA-Z0-9_]{3,16}$`) ve canlı `stdout`/`stderr` konsol izleyici.

## Teknoloji Yığını ve Katmanlı Mimari
- **Framework:** Tauri v2
- **Backend:** Rust (`src-tauri/src/core/` uygulama katmanı, `src-tauri/src/infra/` altyapı katmanı)
- **Frontend:** TypeScript + React + Tailwind CSS (`src/` sunum katmanı — dosya I/O ve ağ isteği içermez)

## Kurulum ve Derleme

### Gereksinimler
- Node.js & npm
- Rust (`rustc`, `cargo`)
- Windows için Visual Studio C++ Build Tools ve WebView2

### Komutlar
```bash
# Bağımlılıkları kur
npm install

# Rust birim testlerini çalıştır
cargo test --manifest-path src-tauri/Cargo.toml

# Geliştirme modunda çalıştır
npm run tauri dev

# Taşınabilir production (.exe) derlemesi al
npm run tauri build
```

Production derlemesi sonrasında taşınabilir ikili dosya `src-tauri/target/release/kerno.exe` konumunda oluşturulur.
