# Kerno - Proje Şartnamesi ve Mimari Plan (PLAN.md)

## 1. Proje Özeti
- **Amaç:** Düşük bellek tüketimli, taşınabilir, reklamsız, sıfır telemetrili ve tamamen açık kaynaklı özel Minecraft başlatıcısı (Launcher).
- **Teknoloji Yığını:**
  - **Framework:** Tauri v2
  - **Backend (Çekirdek & Altyapı):** Rust
  - **Frontend (Arayüz):** TypeScript + React + Tailwind CSS (gereksiz ağır kütüphane veya ikon paketi eklenmez; ikonlar satır içi SVG ile çizilir)
- **Çalışma Modu:** Çevrimdışı (Offline) mod odaklı; paylaşılan büyük oyun/Java varlıkları (`mc_data/`) ve izole profil (instance) klasörleri (`mc_data/instances/<profile_id>/`) destekli.

---

## 2. Ajan Çalışma Kuralları (Kesin Sınırlar)
1. **Mimariye Sadakat:** Aşağıda tanımlanan katmanlı yapı ve klasör şeması dışına çıkılamaz.
2. **Sıfır Güven, Gizlilik ve Ağ Politikası:**
   - Uygulama dışarıya hiçbir telemetri, analitik veya kullanıcı verisi gönderemez.
   - **Katı Mojang İndirme Beyaz Listesi (`ALLOWED_MOJANG_HOSTS`):** Tüm sürüm manifesti, oyun dosyası ve Java Runtime indirmeleri **yalnızca** HTTPS üzerinden resmi Mojang/Minecraft alan adlarıyla sınırlı kalmaya devam eder:
     - `piston-meta.mojang.com`
     - `launchermeta.mojang.com`
     - `launcher.mojang.com`
     - `piston-data.mojang.com`
     - `libraries.minecraft.net`
     - `resources.download.minecraft.net`
   - Java runtime indirmeleri 0 yeni bağımlılıkla, doğrudan resmi Mojang Java Runtime Manifesti üzerinden yapılır; üçüncü taraf Java indirme kaynakları kullanılmaz.
   - **Manuel Güncelleme Kontrolü İstisnası (`v0.4.0`):** Yalnızca kullanıcının Ayarlar sekmesindeki **Güncelleme Denetle** butonuna manuel basmasıyla tetiklenen isteğe bağlı sürüm kontrolü için `api.github.com` (`https://api.github.com/repos/Emresp/Kerno-Launcher/releases/latest`) adresine ayrı ve açık bir izin tanımlanır. Arka planda otomatik güncelleme kontrolü kesinlikle yasaktır; bu istisna oyun/Java indirme motorunun katı Mojang beyaz listesini gevşetmez.
   - **Gelecek Mod Desteği Notu (`v0.5.0`):** İleride eklenecek Fabric mod yükleyici ve Modrinth mod tarayıcısı için gerekli resmi Fabric / Modrinth alan adları yalnızca kullanıcı mod özelliklerini kullandığında devreye alınacak ayrı ve açık beyaz listelerle tanımlanacaktır.
3. **Bağımlılık Disiplini:** Gereksiz dış kütüphane (`crate` veya `npm` paketi) eklenmeyecek; her yeni bağımlılık kullanıcı onayına sunulacak.
4. **Güvenli Süreç Başlatma:** Sistem kabuğu (`cmd`, `powershell`, `sh`) üzerinden string birleştirerek komut çalıştırmak yasaktır. Tüm süreçler (Java tarama, Minecraft başlatma, Windows Dosya Gezgini açma) argüman dizisiyle (`std::process::Command`) güvenli şekilde başlatılır.
5. **Adım Adım İlerleme:** Bir fazın "Kabul ve Test Kriterleri" kullanıcı tarafından onaylanmadan sonraki faza geçilemez.

---

## 3. Katmanlı Mimari, Klasör ve Veri Yerleşimi

Sistem kesin çizgilerle 3 katmana ayrılır:
- **Sunum Katmanı (`src/`):** Sadece arayüzü çizer, kullanıcı girdisini alır ve Tauri IPC komutlarını çağırır. Dosya I/O, ağ isteği veya iş mantığı içermez.
- **Uygulama Katmanı (`src-tauri/src/core/`):** Ayar/şema migrasyonu, profil (instance) yönetimi, sürüm/Java önbelleği ve kurulum/başlatma orkestrasyonu.
- **Altyapı Katmanı (`src-tauri/src/infra/`):** Resmi Mojang manifest ayrıştırma, paralel indirme, SHA-1 doğrulama, sistem + yönetilen Java tespiti, alt süreç yönetimi, yerel dosya sistemi işlemleri ve isteğe bağlı manuel güncelleme kontrolü.

### Kaynak Kodu Yapısı

    project-root/
    ├── PLAN.md
    ├── README.md
    ├── LICENSE                             # MIT Lisansı (v0.4.0)
    ├── app-icon.png
    ├── .github/
    │   └── workflows/
    │       └── release.yml                 # Otomatik Windows derleme + SHA256SUMS.txt + Release (v0.4.0)
    ├── src/                                # Frontend (Sunum Katmanı)
    │   ├── assets/
    │   │   └── logo.png                    # 128x128 optimize K monogramı logosu
    │   ├── components/
    │   │   ├── Sidebar.tsx                 # Sol kenar çubuğu (Oyna, Konsol, Ayarlar + alt hızlı profil değiştirici ve Profiller)
    │   │   ├── ProfilesView.tsx            # Kart düzeninde izole profil yönetimi sekmesi (v0.4.0)
    │   │   ├── ProfileModal.tsx            # Yeni Profil / Profili Düzenle penceresi + tek aranabilir sürüm seçici (v0.4.0)
    │   │   ├── VersionSelect.tsx           # Aranabilir sürüm seçici + Kurulu hızlı erişim (ProfileModal içinde)
    │   │   ├── JavaStatusBadge.tsx         # Proaktif Java durum rozeti + Java Kur butonu
    │   │   ├── JavaInstallModal.tsx        # Onaylı Mojang Java kurulum penceresi
    │   │   ├── ProgressBar.tsx             # Oyun ve Java runtime ilerleme çubukları
    │   │   ├── LogViewer.tsx               # 1.500 satır sınırlı canlı konsol
    │   │   └── SettingsView.tsx            # RAM çipleri, mc_data yolu, yönetilen Java ve güncelleme denetle
    │   ├── services/
    │   │   └── tauri.ts                    # Tauri IPC invoke ve event dinleyicileri
    │   ├── types/
    │   │   └── index.ts                    # TypeScript arayüzleri (models.rs ile birebir uyumlu)
    │   ├── App.tsx
    │   ├── main.tsx
    │   ├── index.css
    │   └── vite-env.d.ts
    └── src-tauri/                          # Backend (Rust)
        └── src/
            ├── main.rs
            ├── lib.rs                      # Uygulama giriş noktası, state ve IPC kayıtları
            ├── commands.rs                 # Frontend'e açılan Tauri IPC komutları
            ├── models.rs                   # Paylaşılan veri yapıları
            ├── error.rs                    # Merkezi hata tipleri (okunabilir Türkçe mesajlar)
            ├── core/
            │   ├── mod.rs
            │   ├── config.rs               # config.json şema v2 migrasyonu, okuma/yazma ve fallback
            │   ├── auth.rs                 # Standart Offline UUID v3 üretimi ve doğrulama
            │   └── launcher.rs             # Önbellek state, profil/oyun/Java kurulum ve başlatma orkestrasyonu
            └── infra/
                ├── mod.rs
                ├── mojang.rs               # Sürüm, asset ve Java Runtime manifest çekme/ayrıştırma
                ├── downloader.rs           # Paralel indirme, bayt ilerleme, retry/backoff, .part ve SHA-1
                ├── java.rs                 # Sistem + yönetilen Java tespiti, önceliklendirme ve güvenli silme
                └── process.rs              # JVM argüman oluşturucu, native çıkarma, alt süreç ve canlı log akışı

### Taşınabilir Veri Yerleşimi (`mc_data/` — Paylaşılan vs. İzole Profiller)

Disk israfını önlemek için büyük oyun ve Java dosyaları `mc_data/` kökünde ortak paylaşılır; yalnızca profil verileri `mc_data/instances/<profile_id>/` altında izole tutulur (`--gameDir` aktif profil klasörüne yönlenir):

    kerno.exe
    config.json                             # schema_version, active_profile_id, genel ayarlar
    mc_data/
    ├── versions/                           # Paylaşılan Minecraft istemci .jar ve .json dosyaları
    ├── libraries/                          # Paylaşılan JVM kütüphaneleri ve native .jar'lar
    ├── assets/                             # Paylaşılan ses/doku varlıkları ve indeksler
    ├── runtimes/                           # Paylaşılan izole Mojang Java runtime'ları (<component>/)
    └── instances/                          # İzole profil (instance) klasörleri (v0.4.0)
        └── <profile_id>/
            ├── profile.json                # Profil meta verisi (id, name, version_id, memory_mb, created_at)
            ├── saves/                      # Profil dünyaları
            ├── options.txt                 # Profil oyun ayarları
            ├── screenshots/                # Profil ekran görüntüleri
            ├── logs/                       # Profil oyun logları
            └── mods/                       # (v0.5.0 itibarıyla) profil modları

---

## 4. IPC Sözleşmesi (Frontend ↔ Backend)

### Komutlar (`invoke`)
- **Yapılandırma ve Sürümler (Mevcut):**
  - `load_config() -> Config`
  - `save_config(config: Config) -> Result<(), String>`
  - `fetch_versions() -> Result<Vec<VersionSummary>, String>`
  - `list_installed_versions() -> Vec<String>`
  - `open_game_dir() -> Result<(), String>`
  - `install_version(version_id: String) -> Result<(), String>`
  - `launch_game(version_id: String, profile_id: Option<String>) -> Result<(), String>`
- **Java Runtime Yönetimi (Mevcut):**
  - `check_java(required_major: u32) -> Result<Option<String>, String>`
  - `check_java_for_version(version_id: String, force_refresh: Option<bool>) -> Result<JavaVersionStatus, String>`
  - `install_java_runtime(component: String) -> Result<ManagedRuntimeInfo, String>`
  - `list_managed_runtimes() -> Result<Vec<ManagedRuntimeInfo>, String>`
  - `delete_managed_runtime(component: String) -> Result<(), String>`
- **İzole Profil Yönetimi ve Manuel Güncelleme (`v0.4.0` — Mevcut):**
  - `list_profiles() -> Result<Vec<Profile>, String>`
  - `create_profile(input: CreateProfileInput) -> Result<Profile, String>`
  - `update_profile(input: UpdateProfileInput) -> Result<Profile, String>`
  - `delete_profile(profile_id: String) -> Result<(), String>`
  - `open_profile_dir(profile_id: String) -> Result<(), String>`
  - `check_for_updates() -> Result<UpdateCheckResult, String>`

### Olaylar (`emit` - Backend → Frontend)
- `download-progress`: `{ stage: string, current: number, total: number, file_name: string }`
- `java-runtime-progress`: `{ component: string, stage: string, current_files: number, total_files: number, downloaded_bytes: number, total_bytes: number, percent: number, file_name: string }`
- `game-log`: `{ level: "stdout" | "stderr", line: string }`
- `game-exit`: `{ code: number | null }`

---

## 5. Hata Yönetimi, Güvenlik ve Düşük Bellek Standartları
- **İndirme Kesintisi (Atomik Yazma):** Her dosya önce `.part` uzantısıyla indirilir. İndirme bitip SHA-1 özeti doğrulandıktan sonra asıl adına taşınır. Yarım kalan/bozuk dosyalar tekrar denemede otomatik tamamlanır; diskte geçerli SHA-1'li dosyalar yeniden indirilmeden atlanır.
- **Eşzamanlılık ve Yeniden Deneme:** Aynı anda en fazla **8–16** paralel indirme yapılır (`Semaphore`, varsayılan 10). Ağ kopmalarında üstel bekleme (*exponential backoff*) ile en fazla 3 kez yeniden denenir.
- **Türkçe Karakter ve Yol Güvenliği:** Windows kullanıcı adında veya klasör yollarında Türkçe karakter/boşluk olması durumunda çökme yaşanmaması için tüm yollar `PathBuf` (UTF-8 güvenli) ile işlenir.
- **Kullanıcı Adı Doğrulama:** Hem Frontend hem Backend tarafında yalnızca `^[a-zA-Z0-9_]{3,16}$` kuralına uyan isimler kabul edilir.
- **Kararlı Şema ve Geriye Uyumlu Migrasyon (`v0.4.0`):**
  - `config.json` dosyası `schema_version` (mevcut hedef: `2`) ve `active_profile_id` alanlarını taşır.
  - `schema_version` alanı olmayan eski `v0.1`–`v0.3` yapılandırmaları bozulmadan otomatik olarak v2 şemasına göç ettirilir: mevcut kullanıcı adı, RAM limiti ve seçili sürüm korunarak bir `"Varsayılan"` profil oluşturulur.
  - JSON gerçekten bozuk veya ayrıştırılamaz durumdaysa mevcut `config.json.bak` yedekleme mekanizması devreye girer ve uygulama çökmeden varsayılan ayarlarla açılır.
- **Profil (Instance) İzolasyonu ve Yol Güvenliği (`v0.4.0`):**
  - Profil kimlikleri (`profile_id`) güvenli slug kurallarına tabi tutulur; `..`, `/`, `\`, `:` ve mutlak yol girişimleri kesinlikle reddedilir.
  - Profil silme yalnızca oyun çalışmıyorken, en az 1 profil kalacak şekilde ve sıkı `mc_data/instances/` üst dizin doğrulamasıyla yapılır.
- **Java Uyuşmazlığı ve Önceliklendirme:** Sürüm JSON'undaki `javaVersion.component` ve `javaVersion.majorVersion` okunur (`javaVersion` yoksa varsayılan `jre-legacy` / `8`). Önce sistem Java kurulumları, ardından `mc_data/runtimes/<component>/bin/java.exe` kontrol edilir. Uyumlu Java yoksa oyun sessizce indirme başlatmaz; kullanıcıya açık uyarı gösterir.
- **Düşük Bellek Disiplini (`v0.2.0`):**
  - Sistem Java kurulumları uygulama state'inde (`LauncherCacheState`) bir kez taranıp önbelleğe alınır (yalnızca kullanıcı yenilemesiyle tekrar taranır).
  - Sürüm bazlı Java gereksinimleri topluca çekilmez; önce diskten, yoksa yalnızca seçilen tekil sürüm için Mojang URL'sinden alınıp bellek içi `HashMap` önbelleğinde tutulur.
  - Konsol log tamponu en fazla **1.500 satır** ile sınırlıdır ve Konsol sekmesi aktif değilken DOM'da render edilmez.
  - Arka planda sürekli çalışan `file watcher`, `setInterval`, otomatik güncelleme kontrolü veya polling döngüsü kurulmaz; tüm taramalar yalnızca uygulama açılışında, kullanıcı aksiyonunda veya ilgili sekme/sürüm seçiminde çalışır.
- **Mojang Java Runtime İndirme Güvenliği (`v0.3.0`):**
  - Runtime kurulumu yalnızca kullanıcının bilgilendirici onay penceresinde (`Onayla ve Kur`) açık onayıyla başlar; sistem `PATH`, Kayıt Defteri veya `Program Files` ayarlarına dokunulmaz, dosyalar yalnızca taşınabilir `mc_data/runtimes/<component>/` altına izole kurulur.
  - Manifestteki `files` haritasında yalnızca `"file"` ve `"directory"` türleri işlenir (`"link"` ve beklenmeyen türler güvenle yoksayılır); tüm göreli yollar `..`, mutlak yol ve sürücü harfi (`:`) kaçışına karşı reddedilir.
  - Kurulum sonunda `mc_data/runtimes/<component>/bin/java.exe -version` çalıştırılarak bütünlük doğrulanır; silme işlemi yalnızca oyun ve kurulum dururken ve sıkı yol doğrulamasıyla tek alt klasör üzerinde çalışır.

---

## 6. Aşamalı Yol Haritası ve Durum

### `v0.1.0` — Çekirdek ve Taşınabilir Temel (Faz 0–4) — [TAMAMLANDI]
- **Faz 0 — Proje İskeleti ve Ortam:** Tauri v2 + Rust + Tailwind katmanlı mimari kurulumu.
- **Faz 1 — Ayar Yönetimi ve Sürüm Listesi:** Atomik `config.json` okuma/yazma, `config.json.bak` koruması ve resmi Mojang kararlı sürüm listesi.
- **Faz 2 — Dayanıklı İndirme Motoru:** İstemci `.jar`, kütüphane, native ve asset dosyalarının paralel, `.part` atomik ve SHA-1 doğrulamalı indirilmesi.
- **Faz 3 — Java Kontrolü ve Offline Başlatıcı:** Standart Offline UUID v3 üretimi, `-Xmx` RAM ayarı, Java tespiti, Zip Slip korumalı native `.dll` çıkarma ve canlı konsol akışı.
- **Faz 4 — Taşınabilir Paketleme:** Ek kurulum gerektirmeyen tek dosya `kerno.exe` üretimi.

### `v0.2.0` — Logo, Sol Menülü Arayüz ve Düşük Bellekli UX — [TAMAMLANDI]
- Özel K monogramı masaüstü ikonları ve optimize `128x128` arayüz logosu.
- Sabit sol kenar çubuğu (**Oyna**, **Konsol**, **Ayarlar**), aranabilir sürüm seçici + **Kurulu** rozeti, akıllı **Oyunu Başlat / İndir ve Başlat** + **Doğrula** butonları.
- Önbellekli proaktif Java durum rozeti, 1.500 satır sınırlı kopyalanabilir konsol, hazır RAM çipleri ve **Klasörü Aç** (`explorer`) aksiyonu.

### `v0.3.0` — Resmi Mojang Java Runtime Yönetimi — [TAMAMLANDI]
- `javaVersion.component` + `majorVersion` çözümleme (`jre-legacy` / `8` fallback) ve **Sistem → Kerno** öncelikli Java seçimi.
- Kullanıcı onay penceresi üzerinden resmi Mojang `all.json` manifestiyle `mc_data/runtimes/<component>/` altına izole, SHA-1 doğrulamalı ve devam edebilir Java runtime kurulumu + `bin/java.exe -version` doğrulaması.
- Ayarlar sekmesinde yönetilen Java kurulumlarının disk boyutu görünümü ve güvenli onaylı silme.

### `v0.4.0` — Kararlı Şema, İzole Profil Yönetimi, Manuel Güncelleme ve Açık Kaynak Hazırlığı — [TAMAMLANDI]
- `config.json` için `schema_version` (`2`), `active_profile_id` ve eski `v0.1`–`v0.3` yapılandırmaları için geriye uyumlu otomatik migrasyon (`config.json.bak` koruması sürer).
- Paylaşılan `mc_data/` varlıkları üzerinde çalışan izole profil (instance) yönetimi (`mc_data/instances/<profile_id>/`, `--gameDir` yönlendirmesi, profil CRUD ve klasör açma).
- Sadeleştirilmiş arayüz: **Oyna** sekmesinde yalnızca kullanıcı adı, salt okunur aktif kurulum özeti (`Profilleri Yönet` bağlantısıyla), proaktif Java rozeti ve akıllı başlatma çubuğu; sol kenar çubuğu altında kompakt hızlı profil değiştirici + ayrı **Profiller** kart sekmesi; tek aranabilir sürüm seçici yalnızca profil oluşturma/düzenleme penceresinde.
- Ayarlar sekmesinde isteğe bağlı manuel **Güncelleme Denetle** (`api.github.com` istisnası, sıfır arka plan kontrolü).
- GitHub Actions otomatik Windows derleme + `SHA256SUMS.txt` + Release iş akışı (`.github/workflows/release.yml`), MIT `LICENSE` ve public vitrin `README.md`.

### `v0.5.0` — Fabric Mod Yükleyici + Modrinth Mod Tarayıcısı — [PLANLANAN]
- Seçili izole profil için Fabric loader kurulumu ve Modrinth üzerinden tek tıkla mod + bağımlılık indirme (ayrı, açık alan adı beyaz listesi ve hash doğrulamasıyla).

### `v1.0.0` — İlk Tam Kararlı Sürüm — [PLANLANAN]
- Kapsamlı hata kurtarma senaryoları, performans/DPI cilası, uçtan uca doğrulama ve kararlı v1.0.0 yayını.

### `v1.1.0` — Yerel Ağ (LAN) Keşfi + Uzaktan Çok Oyunculu — [PLANLANAN]
- Yerel ağ (LAN) keşfi ve uzaktan birlikte oynama (`iroh` P2P tünel / yönetilen yerel sunucu).

### `v1.2.0` — Microsoft Oturumu — [PLANLANAN]
- İsteğe bağlı resmi Microsoft/Xbox OAuth2 oturum açma ve güvenli token saklama (çevrimdışı ve sıfır telemetri varsayılanını bozmadan).

### `v1.3.0` — Çapraz Platform Desteği ve NeoForge — [PLANLANAN]
- Linux (`AppImage`), macOS derleme/paketleme desteği ve NeoForge mod yükleyici entegrasyonu.
