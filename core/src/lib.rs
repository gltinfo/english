//! Dữ liệu dùng chung cho app và server: 44 âm IPA, nhân vật Sound Buddy, bài học.

use serde::Serialize;

/// Khu đảo trên bản đồ, tương ứng một nhóm trong bảng IPA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// Rừng Nguyên Âm Ngắn
    ShortVowel,
    /// Biển Nguyên Âm Dài
    LongVowel,
    /// Núi Nguyên Âm Đôi
    Diphthong,
    /// Làng Phụ Âm Cặp (vô thanh / hữu thanh)
    PairedConsonant,
    /// Thung Lũng Phụ Âm Khác
    OtherConsonant,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::ShortVowel,
        Group::LongVowel,
        Group::Diphthong,
        Group::PairedConsonant,
        Group::OtherConsonant,
    ];

    /// Tên khu đảo hiển thị cho bé.
    pub fn island_name(self) -> &'static str {
        match self {
            Group::ShortVowel => "Rừng Nguyên Âm Ngắn",
            Group::LongVowel => "Biển Nguyên Âm Dài",
            Group::Diphthong => "Núi Nguyên Âm Đôi",
            Group::PairedConsonant => "Làng Phụ Âm Cặp",
            Group::OtherConsonant => "Thung Lũng Phụ Âm Khác",
        }
    }
}

/// Độ khó với trẻ Việt Nam, quyết định thứ tự học.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    /// Gần với âm tiếng Việt.
    Easy,
    Medium,
    /// Không có trong tiếng Việt hoặc dễ nhầm (/θ/, /ʃ/, /r/, dài–ngắn...).
    Hard,
}

/// Một âm trong bảng IPA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Phoneme {
    /// Ký hiệu IPA, ví dụ "æ".
    pub symbol: &'static str,
    pub group: Group,
    pub difficulty: Difficulty,
    /// Từ ví dụ cho bé (có âm ở đầu/giữa/cuối).
    pub examples: &'static [&'static str],
}

macro_rules! p {
    ($sym:literal, $g:ident, $d:ident, [$($w:literal),+ $(,)?]) => {
        Phoneme { symbol: $sym, group: Group::$g, difficulty: Difficulty::$d, examples: &[$($w),+] }
    };
}

/// Toàn bộ 44 âm IPA (giọng Anh–Anh chuẩn), theo thứ tự bảng.
pub const PHONEMES: [Phoneme; 44] = [
    // Nguyên âm ngắn (7)
    p!("ɪ", ShortVowel, Hard, ["ship", "fish", "sit"]),
    p!("e", ShortVowel, Easy, ["egg", "bed", "red"]),
    p!("æ", ShortVowel, Medium, ["apple", "cat", "hat"]),
    p!("ʌ", ShortVowel, Medium, ["cup", "sun", "bus"]),
    p!("ɒ", ShortVowel, Easy, ["dog", "hot", "box"]),
    p!("ʊ", ShortVowel, Medium, ["book", "foot", "put"]),
    p!("ə", ShortVowel, Medium, ["banana", "teacher", "sofa"]),
    // Nguyên âm dài (5)
    p!("iː", LongVowel, Medium, ["sheep", "tree", "eat"]),
    p!("ɑː", LongVowel, Easy, ["car", "star", "father"]),
    p!("ɔː", LongVowel, Medium, ["ball", "door", "horse"]),
    p!("uː", LongVowel, Easy, ["moon", "blue", "shoe"]),
    p!("ɜː", LongVowel, Hard, ["bird", "girl", "turtle"]),
    // Nguyên âm đôi (8)
    p!("eɪ", Diphthong, Easy, ["cake", "rain", "play"]),
    p!("aɪ", Diphthong, Easy, ["kite", "eye", "bike"]),
    p!("ɔɪ", Diphthong, Easy, ["boy", "toy", "coin"]),
    p!("aʊ", Diphthong, Easy, ["cow", "house", "mouth"]),
    p!("əʊ", Diphthong, Medium, ["boat", "home", "snow"]),
    p!("ɪə", Diphthong, Medium, ["ear", "here", "deer"]),
    p!("eə", Diphthong, Medium, ["bear", "chair", "hair"]),
    p!("ʊə", Diphthong, Hard, ["tour", "pure", "cure"]),
    // Phụ âm cặp vô thanh / hữu thanh (16)
    p!("p", PairedConsonant, Easy, ["pig", "apple", "cup"]),
    p!("b", PairedConsonant, Easy, ["ball", "rabbit", "crab"]),
    p!("t", PairedConsonant, Easy, ["tiger", "water", "cat"]),
    p!("d", PairedConsonant, Easy, ["dog", "ladder", "bed"]),
    p!("k", PairedConsonant, Easy, ["cat", "monkey", "book"]),
    p!("g", PairedConsonant, Medium, ["goat", "tiger", "bag"]),
    p!("f", PairedConsonant, Easy, ["fish", "coffee", "leaf"]),
    p!("v", PairedConsonant, Easy, ["van", "seven", "five"]),
    p!("θ", PairedConsonant, Hard, ["thumb", "three", "bath"]),
    p!("ð", PairedConsonant, Hard, ["this", "mother", "with"]),
    p!("s", PairedConsonant, Medium, ["sun", "glasses", "bus"]),
    p!("z", PairedConsonant, Hard, ["zoo", "lazy", "nose"]),
    p!("ʃ", PairedConsonant, Hard, ["shoe", "fishing", "fish"]),
    p!(
        "ʒ",
        PairedConsonant,
        Hard,
        ["television", "treasure", "garage"]
    ),
    p!("tʃ", PairedConsonant, Medium, ["chair", "teacher", "watch"]),
    p!("dʒ", PairedConsonant, Hard, ["jam", "orange", "bridge"]),
    // Phụ âm khác (8)
    p!("m", OtherConsonant, Easy, ["moon", "lemon", "jam"]),
    p!("n", OtherConsonant, Easy, ["nose", "banana", "sun"]),
    p!("ŋ", OtherConsonant, Medium, ["sing", "ring", "king"]),
    p!("h", OtherConsonant, Easy, ["hat", "house", "hello"]),
    p!("l", OtherConsonant, Easy, ["lion", "yellow", "ball"]),
    p!("r", OtherConsonant, Hard, ["red", "rabbit", "carrot"]),
    p!("w", OtherConsonant, Easy, ["water", "window", "sandwich"]),
    p!("j", OtherConsonant, Medium, ["yes", "yellow", "yo-yo"]),
];

/// Tìm âm theo ký hiệu IPA.
pub fn phoneme(symbol: &str) -> Option<&'static Phoneme> {
    PHONEMES.iter().find(|p| p.symbol == symbol)
}

/// Các âm thuộc một khu đảo.
pub fn by_group(group: Group) -> impl Iterator<Item = &'static Phoneme> {
    PHONEMES.iter().filter(move |p| p.group == group)
}

/// Thứ tự học đề xuất: âm dễ trước, âm khó với trẻ Việt sau
/// (giữ thứ tự bảng trong cùng một mức độ khó).
pub fn learning_order() -> Vec<&'static Phoneme> {
    let mut v: Vec<_> = PHONEMES.iter().collect();
    v.sort_by_key(|p| p.difficulty);
    v
}

/// Nhân vật AI gắn với một âm.
#[derive(Debug, Clone, Copy, Serialize)]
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
    use std::collections::HashSet;

    #[test]
    fn has_44_unique_phonemes() {
        let symbols: HashSet<_> = PHONEMES.iter().map(|p| p.symbol).collect();
        assert_eq!(symbols.len(), 44);
    }

    #[test]
    fn group_sizes_match_ipa_chart() {
        let sizes: Vec<_> = Group::ALL.iter().map(|&g| by_group(g).count()).collect();
        assert_eq!(sizes, [7, 5, 8, 16, 8]);
    }

    #[test]
    fn learning_order_starts_easy_ends_hard() {
        let order = learning_order();
        assert_eq!(order.len(), 44);
        assert!(order.windows(2).all(|w| w[0].difficulty <= w[1].difficulty));
        assert_eq!(order.last().unwrap().difficulty, Difficulty::Hard);
    }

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

    #[test]
    fn serializes_to_json() {
        let json = serde_json::to_string(phoneme("θ").unwrap()).unwrap();
        assert!(json.contains("\"group\":\"paired_consonant\""));
    }
}
