# Kerno - Proje Şartnamesi ve Mimari Plan (PLAN.md)

## 1. Proje Özeti
- **Amaç:** Düşük bellek tüketimli, taşınabilir, reklamsız, sıfır telemetrili ve tamamen açık kaynaklı özel Minecraft başlatıcısı (Launcher).
- **Teknoloji Yığını:**
  - **Framework:** Tauri v2
  - **Backend (Çekirdek & Altyapı):** Rust
  - **Frontend (Arayüz):** TypeScript + HTML + Tailwind CSS (Framework olarak sadece sade React veya Vanilla TS — gereksiz ağır kütüphane eklenmeyecek)
- **Çalışma Modu:** Çevrimdışı (Offline) mod odaklı, izole oyun dizini destekli.

---

## 2. Ajan Çalışma Kuralları (Kesin Sınırlar)
1. **Mimariye Sadakat:** Aşağıda tanımlanan katmanlı yapı ve klasör şeması dışına çıkılamaz.
2. **Sıfır Güven ve Gizlilik:**
   - Uygulama dışarıya hiçbir telemetri, analitik veya kullanıcı verisi gönderemez.
   - Ağ istekleri **yalnızca** resmi Mojang/Minecraft sunucularına yapılabilir:
     - `piston-meta.mojang.com` / `launchermeta.mojang.com`
     - `piston-data.mojang.com`
     - `libraries.minecraft.net`
     - `resources.download.minecraft.net`
   - (Opsiyonel Java indirme modülü eklenirse yalnızca resmi Adoptium/Temurin API'sine izin verilir.)
3. **Bağımlılık Disiplini:** Gereksiz dış kütüphane (`crate` veya `npm` paketi) eklenmeyecek; her yeni bağımlılık kullanıcı onayına sunulacak.
4. **Güvenli Süreç Başlatma:** Sistem kabuğu (`cmd`, `powershell`, `sh`) üzerinden string birleştirerek komut çalıştırmak yasaktır. Tüm süreçler argüman dizisiyle (`std::process::Command`) güvenli şekilde başlatılır.
5. **Adım Adım İlerleme:** Bir fazın "Kabul ve Test Kriterleri" kullanıcı tarafından onaylanmadan sonraki faza geçilemez.

---

## 3. Katmanlı Mimari ve Klasör Yapısı

Sistem kesin çizgilerle 3 katmana ayrılır:
- **Sunum Katmanı (`src/`):** Sadece arayüzü çizer, kullanıcı girdisini alır ve Tauri IPC komutlarını çağırır. Dosya I/O, ağ isteği veya iş mantığı içermez.
- **Uygulama Katmanı (`src-tauri/src/core/`):** Ayar doğrulama, sürüm/profil yönetimi ve başlatma akışı orkestrasyonu.
- **Altyapı Katmanı (`src-tauri/src/infra/`):** Paralel indirme, SHA-1 doğrulama, Java tespiti, alt süreç yönetimi ve yerel dosya sistemi işlemleri.

    project-root/
    ├── PLAN.md
    ├── src/                        # Frontend (Sunum Katmanı)
    │   ├── components/             # Modüler UI bileşenleri (Header, VersionSelect, ProgressBar, LogViewer)
    │   ├── services/               # Tauri IPC invoke ve event dinleyicileri
    │   ├── types/                  # TypeScript arayüzleri (Backend modelleriyle birebir uyumlu)
    │   └── main.ts / App.tsx
    └── src-tauri/                  # Backend (Rust)
        └── src/
            ├── main.rs / lib.rs    # Uygulama giriş noktası ve IPC kayıtları
            ├── commands.rs         # Frontend'e açılan Tauri komutları
            ├── models.rs           # Paylaşılan veri yapıları (Config, VersionInfo, ProgressEvent)
            ├── error.rs            # Merkezi hata tipleri (Frontend'e okunabilir mesaj döner)
            ├── core/
            │   ├── config.rs       # config.json okuma/yazma ve fallback
            │   ├── auth.rs         # Standart Offline UUID üretimi ve kullanıcı adı doğrulama
            │   └── launcher.rs     # İndirme + Java + Başlatma orkestrasyonu
            └── infra/
                ├── mojang.rs       # Manifest çekme ve JSON ayrıştırma
                ├── downloader.rs   # Paralel indirme, retry/backoff, atomik yazma ve SHA-1
                ├── java.rs         # Sistemde uygun Java sürümü tespiti
                └── process.rs      # JVM argüman oluşturucu, subprocess ve canlı log akışı

---

## 4. IPC Sözleşmesi (Frontend ↔ Backend)

### Komutlar (`invoke`)
- `load_config() -> Config`
- `save_config(config: Config) -> Result<(), String>`
- `fetch_versions() -> Result<Vec<VersionSummary>, String>`
- `check_java(required_major: u32) -> Result<Option<String>, String>`
- `install_version(version_id: String) -> Result<(), String>`
- `launch_game(version_id: String) -> Result<(), String>`

### Olaylar (`emit` - Backend → Frontend)
- `download-progress`: `{ stage: string, current: number, total: number, file_name: string }`
- `game-log`: `{ level: "stdout" | "stderr", line: string }`
- `game-exit`: `{ code: number | null }`

---

## 5. Hata Yönetimi ve Kenar Durum (Edge Case) Standartları
- **İndirme Kesintisi (Atomik Yazma):** Her dosya önce `.part` uzantısıyla indirilir. İndirme bitip SHA-1 özeti doğrulandıktan sonra asıl adına taşınır. Yarım kalan/bozuk dosyalar tekrar açılışta otomatik tamamlanır.
- **Eşzamanlılık ve Yeniden Deneme:** Aynı anda en fazla **8–16** paralel indirme yapılır (Semaphore). Ağ kopmalarında üstel bekleme (*exponential backoff*) ile en fazla 3 kez yeniden denenir.
- **Türkçe Karakter ve Yol Güvenliği:** Windows kullanıcı adında veya klasör yollarında Türkçe karakter/boşluk olması durumunda çökme yaşanmaması için tüm yollar `PathBuf` (UTF-8 güvenli) ile işlenir.
- **Kullanıcı Adı Doğrulama:** Hem Frontend hem Backend tarafında yalnızca `^[a-zA-Z0-9_]{3,16}$` kuralına uyan isimler kabul edilir.
- **Bozuk Config Koruması:** `config.json` bozulmuşsa yedeklenir (`config.json.bak`) ve uygulama çökmeden varsayılan ayarlarla açılır.
- **Java Uyuşmazlığı:** Mojang manifestindeki `javaVersion.majorVersion` değeri okunur; uyumsuz Java ile sessiz çökme engellenip kullanıcıya net uyarı verilir.

---

## 6. Aşamalı Yol Haritası ve Test Kriterleri

### Faz 0: Proje İskeleti ve Ortam
- Tauri v2 + Rust + Tailwind iskeletinin kurulması, yukarıdaki klasör yapısının oluşturulması.
- **Test Kriteri:** Uygulama hatasız derlenip açılıyor; boşta RAM tüketimi düşük; ilk Git commit alındı.

### Faz 1: Ayar Yönetimi ve Sürüm Listesi
- `config.json` okuma/yazma ve Mojang `version_manifest.json` üzerinden kararlı (release) sürümlerin listelenmesi.
- **Test Kriteri:** İnternet kapalıyken uygulama çökmeden anlamlı hata veriyor. `config.json` elle bozulduğunda uygulama çökmeden varsayılana dönüyor.

### Faz 2: Dayanıklı İndirme Motoru
- Seçilen sürümün istemci `.jar`, kütüphane, native ve asset dosyalarının paralel indirilmesi, SHA-1 kontrolü ve `download-progress` event akışı.
- **Test Kriteri:** İndirme %50 civarındayken uygulama Görev Yöneticisi'nden zorla kapatılır. Tekrar açıldığında bozuk dosya bırakmadan kaldığı yerden tamamlar.

### Faz 3: Java Kontrolü ve Offline Başlatıcı
- Offline UUID üretimi, RAM (`-Xmx`) ayarı, Java tespiti, native `.dll`/`.so` çıkarma, alt süreç başlatma ve canlı konsol log penceresi.
- **Test Kriteri:** Türkçe karakter/boşluk içeren bir klasör yolunda oyun sorunsuz açılıyor. Türkçe karakterli kullanıcı adı engelleniyor. Oyun çökerse log penceresinde hata çıktısı görünüyor.

### Faz 4: Arayüz Cilası ve Taşınabilir Paketleme
- Sade, karanlık temalı modern arayüzün tamamlanması ve taşınabilir (`.exe` / installer) derleme alınması.
- **Test Kriteri:** Farklı bir klasörde/bilgisayarda ek kurulum istemeden çalışıyor.

### Faz 5: Ağ Özellikleri (LAN Keşfi ve Uzaktan Bağlantı) — [BEKLEMEDE]
- **Durum:** Bu fazın teknik kararları (yerel ağ UDP Multicast keşfi ve uzak bağlantı için `iroh` / `rathole` veya hibrit yapı) Faz 4 tamamlandığında netleştirilip plana eklenecektir.