# Kerno - Proje Şartnamesi ve Mimari Plan (PLAN.md)

## 1. Proje Özeti
- **Amaç:** Düşük bellek tüketimli, taşınabilir, reklamsız, sıfır telemetrili ve tamamen açık kaynaklı özel Minecraft başlatıcısı (Launcher).
- **Teknoloji Yığını:**
  - **Framework:** Tauri v2
  - **Backend (Çekirdek & Altyapı):** Rust
  - **Frontend (Arayüz):** TypeScript + React + Tailwind CSS (gereksiz ağır kütüphane veya ikon paketi eklenmez; ikonlar satır içi SVG ile çizilir)
- **Çalışma Modu:** Çevrimdışı (Offline) mod odaklı, izole oyun dizini (`mc_data/`) ve izole Java runtime (`mc_data/runtimes/`) destekli.

---

## 2. Ajan Çalışma Kuralları (Kesin Sınırlar)
1. **Mimariye Sadakat:** Aşağıda tanımlanan katmanlı yapı ve klasör şeması dışına çıkılamaz.
2. **Sıfır Güven ve Gizlilik:**
   - Uygulama dışarıya hiçbir telemetri, analitik veya kullanıcı verisi gönderemez.
   - Tüm sürüm manifesti, oyun dosyası ve Java Runtime indirmeleri **yalnızca** HTTPS üzerinden resmi Mojang/Minecraft alan adlarıyla sınırlıdır (`ALLOWED_MOJANG_HOSTS` beyaz listesi):
     - `piston-meta.mojang.com`
     - `launchermeta.mojang.com`
     - `launcher.mojang.com`
     - `piston-data.mojang.com`
     - `libraries.minecraft.net`
     - `resources.download.minecraft.net`
   - Java runtime indirmeleri 0 yeni bağımlılıkla, doğrudan resmi Mojang Java Runtime Manifesti (`piston-meta.mojang.com` / `piston-data.mojang.com` / `launchermeta.mojang.com` / `launcher.mojang.com`) üzerinden yapılır; üçüncü taraf indirme kaynakları kullanılmaz.
3. **Bağımlılık Disiplini:** Gereksiz dış kütüphane (`crate` veya `npm` paketi) eklenmeyecek; her yeni bağımlılık kullanıcı onayına sunulacak.
4. **Güvenli Süreç Başlatma:** Sistem kabuğu (`cmd`, `powershell`, `sh`) üzerinden string birleştirerek komut çalıştırmak yasaktır. Tüm süreçler (Java tarama, Minecraft başlatma, Windows Dosya Gezgini açma) argüman dizisiyle (`std::process::Command`) güvenli şekilde başlatılır.
5. **Adım Adım İlerleme:** Bir fazın "Kabul ve Test Kriterleri" kullanıcı tarafından onaylanmadan sonraki faza geçilemez.

---

## 3. Katmanlı Mimari ve Klasör Yapısı

Sistem kesin çizgilerle 3 katmana ayrılır:
- **Sunum Katmanı (`src/`):** Sadece arayüzü çizer, kullanıcı girdisini alır ve Tauri IPC komutlarını çağırır. Dosya I/O, ağ isteği veya iş mantığı içermez.
- **Uygulama Katmanı (`src-tauri/src/core/`):** Ayar doğrulama, sürüm/profil/Java önbellek yönetimi ve kurulum/başlatma akışı orkestrasyonu.
- **Altyapı Katmanı (`src-tauri/src/infra/`):** Resmi Mojang manifest ayrıştırma, paralel indirme, SHA-1 doğrulama, sistem + yönetilen Java tespiti, alt süreç yönetimi ve yerel dosya sistemi işlemleri.

    project-root/
    ├── PLAN.md
    ├── README.md
    ├── app-icon.png
    ├── src/                                # Frontend (Sunum Katmanı)
    │   ├── assets/
    │   │   └── logo.png                    # 128x128 optimize K monogramı logosu
    │   ├── components/
    │   │   ├── Sidebar.tsx                 # Sol kenar çubuğu (Oyna, Konsol, Ayarlar)
    │   │   ├── VersionSelect.tsx           # Aranabilir sürüm seçici + Kurulu hızlı erişim
    │   │   ├── JavaStatusBadge.tsx         # Proaktif Java durum rozeti + Java Kur butonu
    │   │   ├── JavaInstallModal.tsx        # Onaylı Mojang Java kurulum penceresi
    │   │   ├── ProgressBar.tsx             # Oyun ve Java runtime ilerleme çubukları
    │   │   ├── LogViewer.tsx               # 1.500 satır sınırlı canlı konsol
    │   │   └── SettingsView.tsx            # RAM çipleri, mc_data yolu ve yönetilen Java listesi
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
            │   ├── config.rs               # config.json okuma/yazma ve bozuk dosya fallback
            │   ├── auth.rs                 # Standart Offline UUID v3 üretimi ve doğrulama
            │   └── launcher.rs             # Önbellek state, oyun & Java kurulum ve başlatma orkestrasyonu
            └── infra/
                ├── mod.rs
                ├── mojang.rs               # Sürüm, asset ve Java Runtime manifest çekme/ayrıştırma
                ├── downloader.rs           # Paralel indirme, bayt ilerleme, retry/backoff, .part ve SHA-1
                ├── java.rs                 # Sistem + yönetilen Java tespiti, önceliklendirme ve güvenli silme
                └── process.rs              # JVM argüman oluşturucu, native çıkarma, alt süreç ve canlı log akışı

---

## 4. IPC Sözleşmesi (Frontend ↔ Backend)

### Komutlar (`invoke`)
- `load_config() -> Config`
- `save_config(config: Config) -> Result<(), String>`
- `fetch_versions() -> Result<Vec<VersionSummary>, String>`
- `list_installed_versions() -> Vec<String>`
- `check_java(required_major: u32) -> Result<Option<String>, String>`
- `check_java_for_version(version_id: String, force_refresh: Option<bool>) -> Result<JavaVersionStatus, String>`
- `install_java_runtime(component: String) -> Result<ManagedRuntimeInfo, String>`
- `list_managed_runtimes() -> Result<Vec<ManagedRuntimeInfo>, String>`
- `delete_managed_runtime(component: String) -> Result<(), String>`
- `open_game_dir() -> Result<(), String>`
- `install_version(version_id: String) -> Result<(), String>`
- `launch_game(version_id: String) -> Result<(), String>`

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
- **Bozuk Config Koruması:** `config.json` bozulmuşsa yedeklenir (`config.json.bak`) ve uygulama çökmeden varsayılan ayarlarla açılır.
- **Java Uyuşmazlığı ve Önceliklendirme:** Sürüm JSON'undaki `javaVersion.component` ve `javaVersion.majorVersion` okunur (`javaVersion` yoksa varsayılan `jre-legacy` / `8`). Önce sistem Java kurulumları, ardından `mc_data/runtimes/<component>/bin/java.exe` kontrol edilir. Uyumlu Java yoksa oyun sessizce indirme başlatmaz; kullanıcıya açık uyarı gösterir.
- **Düşük Bellek Disiplini (`v0.2.0`):**
  - Sistem Java kurulumları uygulama state'inde (`LauncherCacheState`) bir kez taranıp önbelleğe alınır (yalnızca kullanıcı yenilemesiyle tekrar taranır).
  - Sürüm bazlı Java gereksinimleri topluca çekilmez; önce diskten, yoksa yalnızca seçilen tekil sürüm için Mojang URL'sinden alınıp bellek içi `HashMap` önbelleğinde tutulur.
  - Konsol log tamponu en fazla **1.500 satır** ile sınırlıdır ve Konsol sekmesi aktif değilken DOM'da render edilmez.
  - Arka planda sürekli çalışan `file watcher`, `setInterval` veya polling döngüsü kurulmaz; tüm taramalar yalnızca uygulama açılışında, kullanıcı aksiyonunda veya ilgili sekme/sürüm seçiminde çalışır.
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

### Faz 5 (`v0.4.0`) — Ağ Özellikleri (LAN Keşfi ve Uzaktan Bağlantı) — [SIRADAKİ HEDEF]
- Yerel ağ (LAN) keşfi ve uzaktan birlikte oynama (tünel / P2P) için mimari tasarım, düşük bellekli protokol seçimi ve güvenlik sınırlarının netleştirilmesi.

### İsteğe Bağlı Gelecek Fikirleri — [BEKLEMEDE]
- İsteğe bağlı resmi Microsoft/Xbox hesap girişi (çevrimdışı ve sıfır telemetri varsayılanını bozmadan).
- Mod yükleyici (Fabric/Quilt vb.) veya çoklu profil/instance profilleri.
