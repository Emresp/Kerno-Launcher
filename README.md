# Kerno

**Kerno**, düşük bellek tüketimli, taşınabilir (*portable*), reklamsız, sıfır telemetrili ve tamamen açık kaynaklı çevrimdışı (*offline*) odaklı Minecraft başlatıcısıdır.

- **Platform:** Windows x64 (tek dosya taşınabilir `kerno.exe`)
- **Teknoloji:** Tauri v2 + Rust + TypeScript / React / Tailwind CSS
- **Sürüm:** `v0.4.0`
- **Lisans:** [MIT](LICENSE)

---

## Gizlilik ve Güvenlik İlkeleri

- **Sıfır Telemetri ve Sıfır Arka Plan Ağı:** Hiçbir analitik, izleme veya kullanıcı verisi dışarıya gönderilmez; arka planda çalışan polling döngüsü, dosya izleyici veya otomatik güncelleme kontrolü yoktur.
- **Katı Mojang İndirme Beyaz Listesi:** Tüm Minecraft sürüm manifesti, oyun dosyası ve Java Runtime indirmeleri **yalnızca** HTTPS üzerinden resmi Mojang/Minecraft alan adlarıyla sınırlıdır:
  `piston-meta.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com`, `piston-data.mojang.com`, `libraries.minecraft.net`, `resources.download.minecraft.net`.
- **İsteğe Bağlı Manuel Güncelleme Kontrolü:** Ayarlar sekmesindeki **Güncelleme Denetle** butonu yalnızca kullanıcı tıkladığında `https://api.github.com/repos/Emresp/Kerno-Launcher/releases/latest` adresini sorgular; bu istisna oyun/Java indirme motorunun katı Mojang beyaz listesini gevşetmez.
- **Sistem Ayarlarına Dokunmayan İzole Java Kurulumu:** İhtiyaç duyulan Java sürümleri kullanıcının açık onayıyla, SHA-1 doğrulamasıyla ve Windows `PATH`, Kayıt Defteri veya `Program Files` ayarlarına dokunmadan yalnızca `mc_data/runtimes/<component>/` altına kurulur.
- **Güvenli Süreç Başlatma ve Yol Güvenliği:** Sistem kabuğu (`cmd` / `powershell` / `sh`) üzerinden string birleştirme yapılmaz; tüm süreçler `std::process::Command` argüman dizisiyle başlatılır. Native `.dll` çıkarmada Zip Slip koruması, profil/runtime yollarında `..`, `/`, `\`, `:` ve mutlak yol reddi ile tüm dosya yollarında UTF-8 güvenli `PathBuf` kullanılır (Türkçe karakter ve boşluk içeren dizinlerle uyumludur).

---

## Özellikler (`v0.4.0`)

- **İzole Profil (Instance) Yönetimi ve Hızlı Değiştirici:** Paylaşılan büyük oyun ve Java varlıkları (`versions/`, `libraries/`, `assets/`, `runtimes/`) ortak `mc_data/` kökünde tutulurken, her profilin dünyaları (`saves/`), ayarları (`options.txt`), ekran görüntüleri ve logları `mc_data/instances/<profile_id>/` altında izole saklanır (`--gameDir` aktif profil klasörüne yönlenir). Ayrı **Profiller** sekmesindeki kart düzeninde profil oluşturma, düzenleme, klasör açma ve son profil korumalı güvenli silme yapılabilir; sol kenar çubuğunun altındaki kompakt değiştirici ile herhangi bir sekmeden aktif profil tek tıkla değiştirilebilir.
- **Sade `Oyna` Sekmesi ve Akıllı Başlatma:** **Oyna** sekmesi yalnızca kullanıcı adı, salt okunur aktif profil/sürüm özeti (`Profilleri Yönet` bağlantısıyla), proaktif Java durumu ve tek tıkla **Oyunu Başlat / İndir ve Başlat** + SHA-1 onarımı için **Doğrula** çubuğuna odaklanır. Aranabilir Minecraft sürüm seçici (ve **Kurulu** rozeti) profil oluşturma/düzenleme penceresinde tek bir yerde yer alır.
- **Kararlı Şema (`schema_version: 2`) ve Geriye Uyumlu Migrasyon:** Eski `v0.1`–`v0.3` `config.json` dosyaları kullanıcı adı, RAM limiti ve seçili sürüm korunarak otomatik olarak `"Varsayılan"` profile göç ettirilir. Gerçekten bozuk JSON dosyaları `config.json.bak` olarak yedeklenip uygulama çökmeden varsayılan ayarlarla açılır.
- **Proaktif Java Rozeti ve Onaylı İzole Kurulum:** Seçili Minecraft sürümüne göre önce sistem Java'sını (`Sistem`), yoksa Kerno runtime'ını (`Kerno`) kontrol eder. Uygun Java yoksa sessiz indirme yapmaz; onay penceresi üzerinden resmi Mojang Java Runtime kurulumu (**Java \<X\> Kur**) sunar, kurulum sonunda `bin/java.exe -version` ile doğrular ve **Ayarlar** sekmesinde disk boyutu + onaylı **Sil** aksiyonu sunar.
- **Manuel Güncelleme Denetle:** **Ayarlar** sekmesinden tek tıkla en son GitHub sürümünü SemVer kurallarıyla mevcut sürümle karşılaştırır.
- **Düşük Bellekli 1.500 Satırlık Canlı Konsol:** `stdout`/`stderr` akışı, `ERROR`/`WARN` renk vurgusu, **Otomatik Kaydır**, **Kopyala** ve **Temizle** kontrolleri. Konsol sekmesi kapalıyken log satırları DOM'da render edilmez.
- **Dayanıklı İndirme Motoru:** `Semaphore` sınırlı (10 paralel) indirme, `.part` atomik yazma, üstel bekleme (*exponential backoff*) ile 3 yeniden deneme ve SHA-1 bütünlük kontrolü.

---

## Kurulum ve Kullanım (Windows x64)

1. [Releases](https://github.com/Emresp/Kerno-Launcher/releases) sayfasından en güncel `kerno.exe` dosyasını (ve isteğe bağlı olarak `SHA256SUMS.txt` dosyasını) indirin.
2. *(Önerilen)* İndirilen dosyanın bütünlüğünü PowerShell ile doğrulayın:
   ```powershell
   Get-FileHash .\kerno.exe -Algorithm SHA256
   ```
   Çıktıdaki özeti `SHA256SUMS.txt` içindeki `kerno.exe` satırıyla karşılaştırın.
3. `kerno.exe` dosyasını dilediğiniz klasöre koyup çalıştırın (ek kurulum gerekmez).
   - **Windows SmartScreen Notu:** Uygulama henüz ücretli dijital kod imzası (EV sertifikası) taşımadığı için ilk açılışta *"Windows bilgisayarınızı korudu"* uyarısı görünebilir. Açık kaynak koddan GitHub Actions üzerinde derlenen ikiliyi çalıştırmak için **Ek bilgi** → **Yine de çalıştır** seçeneğini kullanabilirsiniz.
4. **Profiller** sekmesinden (veya sol alttaki hızlı değiştiriciden) profilinizi ve Minecraft sürümünüzü belirleyin; **Oyna** sekmesinden kullanıcı adınızı girip oyunu başlatın. Sisteminizde uygun Java yoksa **Java \<X\> Kur** butonuyla resmi Mojang runtime'ını izole kurabilirsiniz.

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

## Katmanlı Mimari ve Kaynaktan Derleme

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

# Taşınabilir Windows (.exe) derlemesi al
npm run tauri build
```

Production derlemesi sonrasında taşınabilir ikili dosya `src-tauri/target/release/kerno.exe` konumunda oluşturulur.

---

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

Bu proje **MIT Lisansı** altında lisanslanmıştır. Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.
