# Kerno

**Kerno**, düşük bellek tüketimli, taşınabilir (portable), reklamsız, sıfır telemetrili ve açık kaynaklı çevrimdışı (offline) odaklı Minecraft başlatıcısıdır.

## Gizlilik ve Güvenlik İlkeleri
- **Sıfır Telemetri:** Hiçbir analitik, izleme veya kullanıcı verisi dışarıya gönderilmez.
- **Yalnızca Resmi Mojang Sunucuları:** Hem Minecraft sürüm/dosya indirmeleri hem de izole Java Runtime kurulumları yalnızca HTTPS üzerinden resmi Mojang alan adlarıyla sınırlıdır (`piston-meta.mojang.com`, `launchermeta.mojang.com`, `launcher.mojang.com`, `piston-data.mojang.com`, `libraries.minecraft.net`, `resources.download.minecraft.net`).
- **Sistem Ayarlarına Dokunmayan İzole Java Kurulumu:** İhtiyaç duyulan Java sürümleri kullanıcının açık onayıyla, SHA-1 bütünlük doğrulamasıyla ve Windows `PATH`, Kayıt Defteri veya `Program Files` ayarlarına hiç dokunmadan yalnızca `mc_data/runtimes/<component>/` klasörüne kurulur.
- **Güvenli Süreç Başlatma:** Sistem kabuğu (`cmd` / `powershell` / `sh`) üzerinden string birleştirme yapılmaz; tüm süreçler `std::process::Command` argüman dizisiyle başlatılır.
- **Zip Slip & Yol Güvenliği:** Native `.dll` çıkarmada Zip Slip koruması, Java manifestinde yalnızca `"file"`/`"directory"` kısıtı + yol kaçışı (`..`, mutlak yol, sürücü harfi) reddi ve tüm dosya yollarında UTF-8 güvenli `PathBuf` kullanılır (Türkçe karakter ve boşluk içeren dizinlerle uyumludur).

## Özellikler
- **Özel Logo ve Sol Kenar Çubuklu Arayüz:** K monogramı masaüstü ikonu ve optimize edilmiş logo ile sabit sol kenar çubuğunda **Oyna**, **Konsol** (oyun çalışırken yeşil durum göstergesi) ve **Ayarlar** sekmeleri.
- **Aranabilir Sürüm Seçici ve Hızlı Erişim:** Tüm kararlı Mojang sürümleri arasında anlık filtreleme, kurulu sürümler için **Kurulu** rozeti ve listenin üstünde tek tıkla hızlı erişim.
- **Akıllı Başlatma ve Onarım:** Seçili sürüm kuruluysa **Oyunu Başlat**, değilse **İndir ve Başlat** olarak çalışan tek ana aksiyon + SHA-1 bütünlük doğrulaması ve onarım için **Doğrula** butonu.
- **Proaktif Java Rozeti ve Onaylı İzole Kurulum:** Seçili Minecraft sürümüne göre önce sistem Java'sını (`Sistem`), yoksa Kerno runtime'ını (`Kerno`) kontrol edip rozette gösterir. Uygun Java yoksa sessiz indirme yapmaz; bilgilendirici onay penceresiyle resmi Mojang Java Runtime kurulumu (**Java \<X\> Kur**) sunar ve kurulum sonunda `bin/java.exe -version` ile doğrular.
- **Ayarlar ve Yönetilen Java Temizliği:** Tek tıkla seçilen hazır RAM çipleri (`2 GB`, `4 GB`, `6 GB`, `8 GB`, `Özel`), `mc_data` yol ayarı + Windows Dosya Gezgini'ni açan **Klasörü Aç** butonu ve **Yönetilen Java Sürümleri** kartında her runtime'ın kapladığı alan (MB) ile onaylı **Sil** aksiyonu.
- **Düşük Bellekli 1.500 Satırlık Konsol:** Canlı `stdout`/`stderr` akışı, `ERROR`/`WARN` renk vurgusu, **Otomatik Kaydır**, **Kopyala** ve **Temizle** kontrolleri. Konsol sekmesi kapalıyken log satırları DOM'da render edilmez; arka planda polling veya dosya izleyici çalışmaz.
- **Tam Taşınabilirlik ve Dayanıklı İndirme:** Tek dosya `kerno.exe` herhangi bir klasörde `config.json` + `mc_data/` ile çalışır; bozuk `config.json` otomatik `config.json.bak` olarak yedeklenir. `Semaphore` sınırlı (10 paralel) indirme, `.part` atomik yazma ve SHA-1 kontrolüyle yarım kalan indirmeler kaldığı yerden devam eder.

## Kullanım (Windows x64)
1. GitHub **Releases** sayfasından en güncel `kerno.exe` dosyasını indirin ve dilediğiniz klasöre koyun (ek kurulum gerektirmez).
2. `kerno.exe` dosyasını çalıştırın.
   - *Windows SmartScreen Notu:* Uygulama henüz ücretli dijital kod imzası (EV sertifikası) taşımadığı için ilk açılışta *"Windows bilgisayarınızı korudu"* uyarısı görünebilir. Kaynak kodu tamamen açık olan derlemeyi çalıştırmak için **Ek bilgi** → **Yine de çalıştır** seçeneğini kullanabilirsiniz.
3. **Oyna** sekmesinden kullanıcı adınızı ve Minecraft sürümünüzü seçin. Seçili sürüm için sisteminizde uygun Java yoksa **Java \<X\> Kur** butonuyla resmi Mojang runtime'ını izole olarak kurup oyunu başlatabilirsiniz.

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

## Yol Haritası
- **v0.1.0 (Tamamlandı):** Çekirdek mimari, dayanıklı paralel indirme motoru, Offline UUID v3 ve taşınabilir paketleme.
- **v0.2.0 (Tamamlandı):** Özel K logosu, sol kenar çubuklu arayüz, aranabilir sürüm seçici, proaktif Java rozeti ve düşük bellek optimizasyonları.
- **v0.3.0 (Tamamlandı):** Resmi Mojang Java Runtime yönetimi (onaylı izole kurulum, öncelikli çözümleme, disk boyutu ve güvenli silme).
- **v0.4.0 (Planlanan):** Yerel ağ (LAN) keşfi ve uzaktan birlikte oynama (ağ/tünel) özellikleri.
- **Gelecek Fikirleri:** İsteğe bağlı Microsoft hesap girişi ve mod yükleyici/profil genişletmeleri.
