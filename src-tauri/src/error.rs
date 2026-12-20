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
}

impl From<KernoError> for String {
    fn from(err: KernoError) -> Self {
        err.to_string()
    }
}
