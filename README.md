<div align="center">

<img src="app-icon.png" alt="Kerno Launcher" width="120" />

<h1>Kerno Launcher</h1>

<p><strong>Düşük bellek tüketimli, taşınabilir, reklamsız, sıfır telemetrili ve açık kaynaklı Minecraft başlatıcısı.</strong></p>

<p>
  <a href="https://github.com/Emresp/Kerno-Launcher/releases/latest">
    <img src="https://img.shields.io/github/v/release/Emresp/Kerno-Launcher?label=S%C3%BCr%C3%BCm&color=10b981" alt="Son Sürüm" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/Emresp/Kerno-Launcher?label=Lisans" alt="MIT Lisansı" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0078d4" alt="Platform: Windows x64" />
  <img src="https://img.shields.io/badge/Teknoloji-Tauri%20v2%20%E2%80%A2%20Rust-18181b" alt="Teknoloji: Tauri v2 ve Rust" />
</p>

<p>
  <a href="#indir">İndir</a> •
  <a href="#ozellikler">Özellikler</a> •
  <a href="#cok-oyunculu-aternos">Çok Oyunculu (Aternos)</a> •
  <a href="#guvenlik-ve-dogrulama">Güvenlik ve Doğrulama</a> •
  <a href="#yol-haritasi">Yol Haritası</a>
</p>

</div>

---

<a id="indir"></a>
## Hızlı İndirme ve Kurulum (Windows x64)

En güncel kararlı sürümü doğrudan GitHub üzerinden indirin:

👉 **[En Güncel Sürümü İndir (Releases / Latest)](https://github.com/Emresp/Kerno-Launcher/releases/latest)**

Releases sayfasındaki **Assets** bölümünden kullanım tercihinize uygun tek dosyayı seçmeniz yeterlidir:

| Dosya | Tür | Kimin İçin? |
| :--- | :--- | :--- |
| **`kerno.exe`** | **Taşınabilir (Önerilen)** | Kurulum yapmadan dilediğiniz klasöre veya USB'ye koyup doğrudan çalıştırmak isteyenler için (`config.json` ve `mc_data/` aynı klasörde tutulur). |
| **`Kerno_0.4.0_x64-setup.exe`** | Klasik Kurulum (NSIS) | Windows kurulum sihirbazı ve Başlat Menüsü kısayolu isteyenler için *(isteğe bağlı `.msi` kurulum paketi de sunulur)*. |
| `Source code (zip / tar.gz)` | Kaynak Kodu | Yalnızca geliştiriciler içindir; oyuncuların bu arşivi indirmesine gerek yoktur. |

> [!NOTE]
> **Windows SmartScreen Uyarısı:** Kerno tamamen açık kaynaklıdır ve GitHub Actions üzerinde otomatik derlenir; ancak henüz ücretli dijital kod imzası (EV sertifikası) taşımadığı için ilk çalıştırmada *"Windows bilgisayarınızı korudu"* penceresi çıkabilir. Devam etmek için **Ek bilgi → Yine de çalıştır** seçeneğini kullanabilirsiniz.

### İlk Başlatma
1. `kerno.exe` dosyasını çalıştırın.
2. **Profiller** sekmesinden (veya sol alttaki hızlı değiştiriciden) profilinizi ve Minecraft sürümünüzü belirleyin.
3. **Oyna** sekmesinden kullanıcı adınızı girip **Oyunu Başlat / İndir ve Başlat** butonuna tıklayın. Sisteminizde uyumlu Java yoksa **Java \<X\> Kur** butonuyla resmi Mojang Java Runtime'ını tek tıkla izole kurabilirsiniz.

---

<a id="ozellikler"></a>
## Özellikler (`v0.4.0`)

- **Hafif ve Hızlı (Tauri v2 + Rust):** Electron tabanlı ağır başlatıcıların aksine sistem WebView2 + Rust çekirdeğiyle çalışır (~5.88 MB tek dosya `kerno.exe`, düşük bellek kullanımı, sıfır arka plan polling veya dosya izleyici).
- **İzole Profil (Instance) Yönetimi:** Paylaşılan büyük oyun ve Java dosyaları (`versions/`, `libraries/`, `assets/`, `runtimes/`) ortak `mc_data/` kökünde tutulurken, her profilin dünyaları (`saves/`), ayarları (`options.txt`), ekran görüntüleri ve logları `mc_data/instances/<profile_id>/` altında ayrı saklanır (`--gameDir`).
  - Ayrı **Profiller** sekmesindeki sade kart düzeninde profil oluşturma, düzenleme, klasör açma ve son profil korumalı güvenli silme yapılabilir.
  - Sol kenar çubuğunun altındaki **hızlı profil değiştirici** ile herhangi bir sekmedeyken aktif profil tek tıkla değiştirilebilir.
- **Sade `Oyna` Sekmesi ve Tek Sürüm Seçici:** **Oyna** sekmesi yalnızca kullanıcı adı, aktif profil/sürüm özeti (`Profilleri Yönet` bağlantısıyla), proaktif Java durumu ve akıllı başlatma çubuğuna (**Doğrula** + **Oyunu Başlat / İndir ve Başlat**) odaklanır. Aranabilir Minecraft sürüm seçici (ve **Kurulu** rozeti) profil oluşturma/düzenleme penceresinde tek bir yerde yer alır.
- **Otomatik Onaylı Resmi Mojang Java Kurulumu:** Seçili sürüm için önce sistem Java'sını (`Sistem`), yoksa Kerno runtime'ını (`Kerno`) kontrol eder. Uyumlu Java yoksa sessiz indirme yapmaz; onay penceresi üzerinden resmi Mojang Java Runtime'ını Windows `PATH` veya Kayıt Defteri'ne hiç dokunmadan `mc_data/runtimes/` altına kurar, `bin/java.exe -version` ile doğrular ve **Ayarlar** sekmesinde disk boyutu + onaylı silme sunar.
- **Kararlı Şema (`schema_version: 2`) ve Güvenli Kurtarma:** Eski `v0.1`–`v0.3` `config.json` dosyaları kullanıcı adı, RAM limiti ve seçili sürüm korunarak otomatik `"Varsayılan"` profile göç ettirilir. Bozuk JSON dosyaları `config.json.bak` olarak yedeklenip uygulama çökmeden varsayılan ayarlarla açılır.
- **Dayanıklı İndirme ve Canlı Konsol:** 10 paralel bağlantılı (`Semaphore`), `.part` atomik yazmalı, üstel beklemeli (3 deneme) ve SHA-1 doğrulamalı indirme motoru; 1.500 satır sınırlı, kopyalanabilir ve yalnızca açıkken DOM'a çizilen canlı konsol.
- **İsteğe Bağlı Manuel Güncelleme Denetle:** **Ayarlar** sekmesinden yalnızca tıkladığınızda en son GitHub sürümünü SemVer kurallarıyla kontrol eder.

---

<a id="cok-oyunculu-aternos"></a>
## Çok Oyunculu (Aternos ve Özel Sunucular)

`v0.4.0` sürümü **çevrimdışı (offline) kimlik** (standart Offline UUID v3) ile çalışır:

- **Aternos** veya kendi barındırdığınız sunuculara bağlanabilmek için sunucu ayarlarında **`online-mode=false`** (Aternos arayüzünde **Ayarlar → Korsan / Cracked**) seçeneğinin açık olması gerekir.
- Resmi Premium sunucular için isteğe bağlı Microsoft oturum açma desteği `v1.2.0` fazında, kolay yerel ağ (LAN) ve uzaktan birlikte oynama desteği ise `v1.1.0` fazında planlanmaktadır.

---

<a id="guvenlik-ve-dogrulama"></a>
## Güvenlik, Gizlilik ve Dosya Doğrulama

- **Sıfır Telemetri ve Sıfır Arka Plan Ağı:** Hiçbir analitik, izleme veya kullanıcı verisi gönderilmez; arka planda çalışan zamanlayıcı, polling veya otomatik güncelleme kontrolü yoktur.
- **Katı Mojang İndirme Beyaz Listesi:** Tüm Minecraft sürüm manifesti, oyun dosyası ve Java Runtime indirmeleri yalnızca HTTPS üzerinden resmi Mojang alan adlarıyla sınırlıdır:
  `piston-meta.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com`, `piston-data.mojang.com`, `libraries.minecraft.net`, `resources.download.minecraft.net`.
- **Ayrı Manuel Güncelleme İstisnası:** `https://api.github.com/repos/Emresp/Kerno-Launcher/releases/latest` adresi **yalnızca** kullanıcı **Ayarlar → Güncelleme Denetle** butonuna bastığında sorgulanır; bu istisna oyun/Java indirme beyaz listesini gevşetmez.
- **Süreç ve Yol Güvenliği:** Kabuk (`cmd` / `powershell` / `sh`) üzerinden string birleştirme yapılmaz (`std::process::Command` argüman dizisi). Native `.dll` çıkarmada Zip Slip koruması, profil/runtime yollarında `..`, `/`, `\`, `:` ve mutlak yol reddi ile tüm dizinlerde UTF-8 güvenli `PathBuf` (Türkçe karakter uyumlu) kullanılır.

### `SHA256SUMS.txt` ile Bütünlük Doğrulama

Releases sayfasından indirdiğiniz dosyanın orijinal GitHub Actions derlemesiyle birebir eşleştiğini PowerShell ile doğrulayabilirsiniz:

```powershell
Get-FileHash .\kerno.exe -Algorithm SHA256
```

Çıktıdaki `Hash` değerini aynı sürümdeki `SHA256SUMS.txt` dosyasının `kerno.exe` satırıyla karşılaştırın.

---

## Taşınabilir Klasör Yapısı

```text
kerno.exe
config.json                   # schema_version: 2, active_profile_id, genel ayarlar
mc_data/
├── versions/                 # Paylaşılan Minecraft istemci .jar ve .json dosyaları
├── libraries/                # Paylaşılan JVM kütüphaneleri ve native .jar'lar
├── assets/                   # Paylaşılan ses/doku varlıkları ve indeksler
├── runtimes/                 # Paylaşılan izole Mojang Java runtime'ları (<component>/)
└── instances/                # İzole profil klasörleri (--gameDir)
    └── <profile_id>/
        ├── profile.json      # id, name, version_id, memory_mb, created_at
        ├── saves/            # Profil dünyaları
        ├── options.txt       # Profil oyun ayarları
        ├── screenshots/      # Profil ekran görüntüleri
        └── logs/             # Profil oyun logları
```

---

## Geliştiriciler İçin (Mimari ve Kaynaktan Derleme)

Kerno 3 katmanlı mimariyle yapılandırılmıştır:
- **Sunum Katmanı (`src/`):** TypeScript + React + Tailwind CSS — yalnızca arayüz ve Tauri IPC çağrıları (dosya I/O ve ağ isteği içermez).
- **Uygulama Katmanı (`src-tauri/src/core/`):** Şema v2 migrasyonu, profil yönetimi, önbellek ve başlatma orkestrasyonu.
- **Altyapı Katmanı (`src-tauri/src/infra/`):** Mojang manifest ayrıştırma, paralel SHA-1 indirme, Java tespiti, güvenli alt süreç yönetimi ve manuel GitHub sürüm kontrolü.

### Gereksinimler
- Node.js 20+ ve npm
- Rust stable (`rustc`, `cargo`)
- Windows için Visual Studio C++ Build Tools ve WebView2

### Komutlar
```bash
# Bağımlılıkları kur
npm ci

# Rust birim testlerini çalıştır
cargo test --manifest-path src-tauri/Cargo.toml

# Frontend üretim derlemesi
npm run build

# Geliştirme modunda çalıştır
npm run tauri dev

# Taşınabilir Windows (.exe) ve kurulum paketlerini derle
npm run tauri build
```

Production derlemesi sonrasında taşınabilir ikili dosya `src-tauri/target/release/kerno.exe` konumunda oluşturulur.

---

<a id="yol-haritasi"></a>
## Yol Haritası

- **v0.1.0 (Tamamlandı):** Çekirdek mimari, dayanıklı paralel indirme motoru, Offline UUID v3 ve taşınabilir paketleme.
- **v0.2.0 (Tamamlandı):** Özel K logosu, sol kenar çubuklu arayüz, aranabilir sürüm seçici, proaktif Java rozeti ve düşük bellek optimizasyonları.
- **v0.3.0 (Tamamlandı):** Resmi Mojang Java Runtime yönetimi (onaylı izole kurulum, öncelikli çözümleme, disk boyutu ve güvenli silme).
- **v0.4.0 (Tamamlandı):** `config.json` şema v2 + geriye uyumlu migrasyon, izole profil yönetimi (`mc_data/instances/`), sadeleştirilmiş **Oyna** + ayrı **Profiller** sekmesi ve sol alt hızlı profil değiştirici, manuel **Güncelleme Denetle**, GitHub Actions Windows Release + `SHA256SUMS.txt` ve MIT lisansı.
- **v0.5.0 (Planlanan):** Fabric mod yükleyici + Modrinth mod tarayıcısı.
- **v1.0.0 (Planlanan):** İlk tam kararlı sürüm, kapsamlı hata kurtarma ve DPI/performans cilası.
- **v1.1.0 (Planlanan):** Yerel ağ (LAN) keşfi + uzaktan çok oyunculu.
- **v1.2.0 (Planlanan):** İsteğe bağlı Microsoft oturumu.
- **v1.3.0 (Planlanan):** Çapraz platform (Linux AppImage, macOS) ve NeoForge desteği.

---

## Lisans

Bu proje **MIT Lisansı** altında lisanslanmıştır (`Copyright (c) 2026 Emre Ayözcan`). Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.
