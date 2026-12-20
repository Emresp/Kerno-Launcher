//! Merkezi hata tipleri - Frontend'e okunabilir Türkçe mesaj döner.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum KernoError {
    #[error("Kullanıcı adı 3-16 karakter uzunluğunda olmalı ve yalnızca İngilizce harf, rakam veya alt çizgi (_) içermelidir.")]
    InvalidUsername,

    #[error("RAM limiti 512 MB ile 32768 MB arasında olmalıdır (girilen: {0} MB).")]
    InvalidRam(u32),

    #[error("Oyun dizini boş olamaz.")]
    InvalidGameDir,

    #[error("Geçersiz profil kimliği: {0}")]
    InvalidProfileId(String),

    #[error("Profil adı 1-40 karakter uzunluğunda olmalıdır.")]
    InvalidProfileName,

    #[error("Seçilen profil bulunamadı ({0}).")]
    ProfileNotFound(String),

    #[error("En az bir profil kalmalıdır; son profil silinemez.")]
    CannotDeleteLastProfile,

    #[error("Oyun çalışırken profil silinemez. Lütfen önce oyunu kapatın.")]
    CannotDeleteProfileWhileGameRunning,

    #[error("Dosya işlemi başarısız oldu: {0}")]
    Io(String),

    #[error("Ayarlar kaydedilirken JSON serileştirme hatası oluştu: {0}")]
    Serialize(String),

    #[error("Mojang sunucusuna bağlanırken zaman aşımı oluştu. İnternet bağlantınızı kontrol edin.")]
    NetworkTimeout,

    #[error("Mojang sunucusuna ulaşılamadı. İnternet bağlantınız kapalı olabilir.")]
    NetworkUnavailable,

    #[error("Mojang sunucusu beklenmeyen bir yanıt döndürdü (HTTP {0}).")]
    HttpStatus(u16),

    #[error("Mojang sürüm listesi ayrıştırılamadı: {0}")]
    ManifestParse(String),

    #[error("Seçilen sürüm ({0}) Mojang manifestinde bulunamadı.")]
    VersionNotFound(String),

    #[error("Güvenlik ihlali: İzin verilmeyen adrese istek engellendi ({0}).")]
    DisallowedHost(String),

    #[error("Manifest içinde geçersiz dosya yolu tespit edildi: {0}")]
    InvalidManifestPath(String),

    #[error("Dosya bütünlük doğrulaması (SHA-1) başarısız: {file_name} (beklenen: {expected}, hesaplanan: {actual})")]
    Sha1Mismatch {
        file_name: String,
        expected: String,
        actual: String,
    },

    #[error("{file_name} indirilemedi ({attempts} deneme sonrası): {reason}")]
    DownloadFailed {
        file_name: String,
        attempts: u32,
        reason: String,
    },

    #[error("Şu anda devam eden başka bir sürüm kurulumu var. Lütfen bitmesini bekleyin.")]
    InstallInProgress,

    #[error("Şu anda devam eden başka bir Java kurulumu var. Lütfen bitmesini bekleyin.")]
    JavaInstallInProgress,

    #[error("Oyun zaten çalışıyor. Yeni bir oturum başlatmak için mevcut oyunu kapatın.")]
    GameAlreadyRunning,

    #[error("Oyun çalışırken yönetilen Java sürümü silinemez. Lütfen önce oyunu kapatın.")]
    CannotDeleteWhileGameRunning,

    #[error("Bu Minecraft sürümü için Java {required} gerekiyor ancak sistemde veya Kerno içinde uygun Java bulunamadı. Lütfen yukarıdaki 'Java {required} Kur' butonunu kullanarak kurun.")]
    JavaNotFound { required: u32 },

    #[error("Bu Minecraft sürümü için en az Java {required} gerekiyor (sistemde tespit edilen: {found}). Lütfen yukarıdaki 'Java {required} Kur' butonunu kullanarak kurun.")]
    IncompatibleJava { required: u32, found: String },

    #[error("Geçersiz Java bileşen adı: {0}")]
    InvalidRuntimeComponent(String),

    #[error("Seçilen Java bileşeni ({0}) resmi Mojang Windows x64 manifestinde bulunamadı.")]
    RuntimeComponentNotFound(String),

    #[error("İndirilen Java runtime doğrulaması başarısız oldu: {0}")]
    RuntimeVerificationFailed(String),

    #[error("Güvenlik ihlali: Native arşivinde Zip Slip (yol kaçışı) tespit edildi: {0}")]
    ZipSlipDetected(String),

    #[error("Native kütüphaneleri çıkarılamadı: {0}")]
    NativeExtract(String),

    #[error("Oyun süreci başlatılamadı: {0}")]
    ProcessSpawn(String),
}

impl From<KernoError> for String {
    fn from(err: KernoError) -> Self {
        err.to_string()
    }
}
