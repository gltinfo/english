//! Nhân vật Sound Buddy gắn với từng âm IPA.

use serde::Serialize;

/// Nhân vật AI gắn với một âm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SoundBuddy {
    pub phoneme: &'static str,
    pub name: &'static str,
    /// Mô tả tính cách, dùng trong system prompt của LLM.
    pub personality: &'static str,
    /// Gợi ý khẩu hình cho bé (tiếng Việt).
    pub mouth_tip: &'static str,
}

/// Các nhân vật đầu tiên (MVP). Phần còn lại sẽ chuyển sang file nội dung.
pub const BUDDIES: &[SoundBuddy] = &[
    SoundBuddy {
        phoneme: "æ",
        name: "Anna Cá Sấu",
        personality: "Vui vẻ, hay đói, thích táo.",
        mouth_tip: "Há miệng thật to như sắp cắn quả táo.",
    },
    SoundBuddy {
        phoneme: "θ",
        name: "Theo Rắn Lè Lưỡi",
        personality: "Hơi nhút nhát, thích đếm số.",
        mouth_tip: "Đặt đầu lưỡi giữa hai hàm răng rồi thổi nhẹ.",
    },
    SoundBuddy {
        phoneme: "ʃ",
        name: "Shushu Thư Viện",
        personality: "Nói nhỏ nhẹ, thích kể chuyện.",
        mouth_tip: "Chu môi ra trước và nói 'shhh' như bảo mọi người im lặng.",
    },
];

/// Tìm nhân vật của một âm.
pub fn buddy(symbol: &str) -> Option<&'static SoundBuddy> {
    BUDDIES.iter().find(|b| b.phoneme == symbol)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phoneme::phoneme;

    #[test]
    fn every_buddy_has_a_phoneme() {
        for b in BUDDIES {
            assert!(
                phoneme(b.phoneme).is_some(),
                "{} không có trong bảng",
                b.phoneme
            );
        }
        assert_eq!(buddy("æ").unwrap().name, "Anna Cá Sấu");
    }
}
