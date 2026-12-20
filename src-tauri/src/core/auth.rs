//! Standart Minecraft çevrimdışı kimlik (Offline UUID v3) ve kullanıcı adı doğrulaması.

use md5::{Digest, Md5};

use crate::core::config::is_valid_username;
use crate::error::KernoError;

/// Standart Minecraft çevrimdışı UUID v3 algoritması:
/// `UUID.nameUUIDFromBytes(("OfflinePlayer:" + username).getBytes(UTF_8))`
pub fn generate_offline_uuid(username: &str) -> Result<String, KernoError> {
    if !is_valid_username(username) {
        return Err(KernoError::InvalidUsername);
    }

    let seed = format!("OfflinePlayer:{username}");
    let mut bytes: [u8; 16] = Md5::digest(seed.as_bytes()).into();

    // RFC 4122 Version 3 (MD5 tabanlı ad-uzayı UUID)
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    // RFC 4122 Variant 1 (10xxxxxx)
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    Ok(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_uuid_v3_matches_minecraft_standard() {
        // Bilinen resmi Java UUID.nameUUIDFromBytes("OfflinePlayer:Notch") vektörü
        let notch_uuid = generate_offline_uuid("Notch").expect("valid username");
        assert_eq!(notch_uuid, "b50ad385-829d-3141-a216-7e7d7539ba7f");

        // Bilinen resmi Java UUID.nameUUIDFromBytes("OfflinePlayer:Steve") vektörü
        let steve_uuid = generate_offline_uuid("Steve").expect("valid username");
        assert_eq!(steve_uuid, "5627dd98-e6be-3c21-b8a8-e92344183641");

        // Tutarlılık ve RFC 4122 v3/variant kontrolü
        let custom = generate_offline_uuid("Emre_01").expect("valid custom");
        assert_eq!(custom, generate_offline_uuid("Emre_01").expect("deterministic"));
        assert_eq!(custom.len(), 36);
        assert_eq!(custom.as_bytes()[14] as char, '3');
        assert!(matches!(
            custom.as_bytes()[19] as char,
            '8' | '9' | 'a' | 'b'
        ));
    }

    #[test]
    fn offline_uuid_rejects_turkish_and_invalid_usernames() {
        assert!(matches!(
            generate_offline_uuid("EmreŞahin"),
            Err(KernoError::InvalidUsername)
        ));
        assert!(matches!(
            generate_offline_uuid("ab"),
            Err(KernoError::InvalidUsername)
        ));
        assert!(matches!(
            generate_offline_uuid("Emre 123"),
            Err(KernoError::InvalidUsername)
        ));
    }
}
