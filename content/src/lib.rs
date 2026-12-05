//! Loader and validator for Sound Buddy TOML content files.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Minimum number of practice words required per Sound Buddy.
pub const MIN_WORDS: usize = 4;
/// Maximum number of practice words allowed per Sound Buddy.
pub const MAX_WORDS: usize = 6;
/// Maximum number of whitespace-separated English words allowed in a scripted line.
pub const MAX_LINE_WORDS: usize = 15;
/// Line IDs that every Sound Buddy file must define.
pub const REQUIRED_LINE_IDS: &[&str] = &["greet", "praise"];

/// Position of the target phoneme within a practice word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Initial,
    Medial,
    Final,
}

impl Position {
    /// Return the lowercase position tag used in TOML files.
    pub fn as_str(self) -> &'static str {
        match self {
            Position::Initial => "initial",
            Position::Medial => "medial",
            Position::Final => "final",
        }
    }
}

/// Vocabulary item practiced with a Sound Buddy.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Word {
    pub en: String,
    pub vi: String,
    pub position: Position,
}

/// Pre-scripted Sound Buddy dialogue line (for cached TTS playback).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Line {
    pub id: String,
    pub en: String,
    pub vi: String,
}

/// Content definition loaded from `content/buddies/<name>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct BuddyContent {
    pub symbol: String,
    pub name: String,
    pub personality: String,
    pub mouth_tip_vi: String,
    pub voice: String,
    #[serde(default)]
    pub minimal_pairs: Vec<[String; 2]>,
    #[serde(default)]
    pub words: Vec<Word>,
    #[serde(default)]
    pub lines: Vec<Line>,
}

/// Severity level of a validation issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
}

/// Single validation finding for a Sound Buddy content file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ValidationIssue {
    pub file: PathBuf,
    pub level: Level,
    pub message_vi: String,
}

/// Errors returned while reading or parsing Sound Buddy TOML files from disk.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("failed to read directory {path}: {source}")]
    ReadDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse TOML in {path}: {source}")]
    ParseToml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
}

/// Load and parse all `.toml` files directly inside `path`, sorted by file path.
pub fn load_dir(path: &Path) -> Result<Vec<(PathBuf, BuddyContent)>, ContentError> {
    let entries = fs::read_dir(path).map_err(|source| ContentError::ReadDir {
        path: path.to_path_buf(),
        source,
    })?;

    let mut toml_paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| ContentError::ReadDir {
            path: path.to_path_buf(),
            source,
        })?;
        let file_path = entry.path();
        if file_path.is_file() && file_path.extension().and_then(|e| e.to_str()) == Some("toml") {
            toml_paths.push(file_path);
        }
    }

    toml_paths.sort();

    let mut items = Vec::with_capacity(toml_paths.len());
    for file_path in toml_paths {
        let raw = fs::read_to_string(&file_path).map_err(|source| ContentError::ReadFile {
            path: file_path.clone(),
            source,
        })?;
        let content: BuddyContent =
            toml::from_str(&raw).map_err(|source| ContentError::ParseToml {
                path: file_path.clone(),
                source,
            })?;
        items.push((file_path, content));
    }

    Ok(items)
}

fn push_issue(
    issues: &mut Vec<ValidationIssue>,
    file: &Path,
    level: Level,
    message_vi: impl Into<String>,
) {
    issues.push(ValidationIssue {
        file: file.to_path_buf(),
        level,
        message_vi: message_vi.into(),
    });
}

fn check_non_empty(issues: &mut Vec<ValidationIssue>, file: &Path, field: &str, value: &str) {
    if value.trim().is_empty() {
        push_issue(
            issues,
            file,
            Level::Error,
            format!("Trường `{field}` không được để trống"),
        );
    }
}

/// Validate parsed Sound Buddy items and return all errors and warnings with Vietnamese messages.
pub fn validate(items: &[(PathBuf, BuddyContent)]) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let mut seen_symbols: HashMap<&str, &Path> = HashMap::new();

    for (file, buddy) in items {
        check_non_empty(&mut issues, file, "symbol", &buddy.symbol);
        check_non_empty(&mut issues, file, "name", &buddy.name);
        check_non_empty(&mut issues, file, "personality", &buddy.personality);
        check_non_empty(&mut issues, file, "mouth_tip_vi", &buddy.mouth_tip_vi);
        check_non_empty(&mut issues, file, "voice", &buddy.voice);

        if !buddy.symbol.trim().is_empty() {
            if sound_core::phoneme(&buddy.symbol).is_none() {
                push_issue(
                    &mut issues,
                    file,
                    Level::Error,
                    format!(
                        "Ký hiệu IPA '{}' không tồn tại trong bảng 44 âm sound_core::PHONEMES",
                        buddy.symbol
                    ),
                );
            }

            if let Some(first_file) = seen_symbols.insert(buddy.symbol.as_str(), file.as_path()) {
                push_issue(
                    &mut issues,
                    file,
                    Level::Error,
                    format!(
                        "Ký hiệu IPA '{}' bị trùng với file {}",
                        buddy.symbol,
                        first_file.display()
                    ),
                );
            }
        }

        if !(MIN_WORDS..=MAX_WORDS).contains(&buddy.words.len()) {
            push_issue(
                &mut issues,
                file,
                Level::Error,
                format!(
                    "Số lượng từ vựng phải nằm trong {MIN_WORDS}–{MAX_WORDS} từ (hiện có {})",
                    buddy.words.len()
                ),
            );
        }

        for (idx, word) in buddy.words.iter().enumerate() {
            let num = idx + 1;
            check_non_empty(&mut issues, file, &format!("words[{num}].en"), &word.en);
            check_non_empty(&mut issues, file, &format!("words[{num}].vi"), &word.vi);
        }

        for pos in [Position::Initial, Position::Medial, Position::Final] {
            if !buddy.words.iter().any(|w| w.position == pos) {
                push_issue(
                    &mut issues,
                    file,
                    Level::Warning,
                    format!(
                        "Thiếu từ ví dụ ở vị trí '{}' (nên có đủ initial/medial/final nếu phù hợp)",
                        pos.as_str()
                    ),
                );
            }
        }

        for &required_id in REQUIRED_LINE_IDS {
            if !buddy.lines.iter().any(|l| l.id == required_id) {
                push_issue(
                    &mut issues,
                    file,
                    Level::Error,
                    format!("Thiếu câu thoại bắt buộc có id '{required_id}'"),
                );
            }
        }

        for (idx, line) in buddy.lines.iter().enumerate() {
            let num = idx + 1;
            check_non_empty(&mut issues, file, &format!("lines[{num}].id"), &line.id);
            check_non_empty(&mut issues, file, &format!("lines[{num}].en"), &line.en);
            check_non_empty(&mut issues, file, &format!("lines[{num}].vi"), &line.vi);

            let word_count = line.en.split_whitespace().count();
            if word_count > MAX_LINE_WORDS {
                push_issue(
                    &mut issues,
                    file,
                    Level::Error,
                    format!(
                        "Câu thoại '{}' (lines[{num}].en) dài {word_count} từ, vượt quá giới hạn {MAX_LINE_WORDS} từ",
                        line.id
                    ),
                );
            }
        }

        for (idx, pair) in buddy.minimal_pairs.iter().enumerate() {
            let num = idx + 1;
            check_non_empty(
                &mut issues,
                file,
                &format!("minimal_pairs[{num}][0]"),
                &pair[0],
            );
            check_non_empty(
                &mut issues,
                file,
                &format!("minimal_pairs[{num}][1]"),
                &pair[1],
            );
        }
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sample_buddy(symbol: &str) -> BuddyContent {
        BuddyContent {
            symbol: symbol.to_owned(),
            name: "Test Buddy".to_owned(),
            personality: "Friendly and cheerful.".to_owned(),
            mouth_tip_vi: "Mở miệng tự nhiên.".to_owned(),
            voice: "child_friendly_female_1".to_owned(),
            minimal_pairs: vec![["ship".to_owned(), "sheep".to_owned()]],
            words: vec![
                Word {
                    en: "shoe".to_owned(),
                    vi: "chiếc giày".to_owned(),
                    position: Position::Initial,
                },
                Word {
                    en: "sheep".to_owned(),
                    vi: "con cừu".to_owned(),
                    position: Position::Initial,
                },
                Word {
                    en: "fishing".to_owned(),
                    vi: "câu cá".to_owned(),
                    position: Position::Medial,
                },
                Word {
                    en: "fish".to_owned(),
                    vi: "con cá".to_owned(),
                    position: Position::Final,
                },
            ],
            lines: vec![
                Line {
                    id: "greet".to_owned(),
                    en: "Hi! Let us learn a new sound.".to_owned(),
                    vi: "Chào bạn! Cùng học âm mới nhé.".to_owned(),
                },
                Line {
                    id: "praise".to_owned(),
                    en: "Great job! That sounded awesome!".to_owned(),
                    vi: "Giỏi lắm! Nghe thật tuyệt!".to_owned(),
                },
                Line {
                    id: "try_again".to_owned(),
                    en: "Nice try! Let us do it again.".to_owned(),
                    vi: "Cố gắng tốt lắm! Làm lại nhé.".to_owned(),
                },
                Line {
                    id: "bye".to_owned(),
                    en: "See you next time, friend!".to_owned(),
                    vi: "Hẹn gặp lại bạn lần sau nhé!".to_owned(),
                },
            ],
        }
    }

    fn errors_only(issues: &[ValidationIssue]) -> Vec<&ValidationIssue> {
        issues.iter().filter(|i| i.level == Level::Error).collect()
    }

    fn warnings_only(issues: &[ValidationIssue]) -> Vec<&ValidationIssue> {
        issues
            .iter()
            .filter(|i| i.level == Level::Warning)
            .collect()
    }

    #[test]
    fn sample_buddy_files_load_and_have_no_errors() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("buddies");
        let items = load_dir(&dir).unwrap();
        assert_eq!(items.len(), 3);

        let issues = validate(&items);
        assert!(
            errors_only(&issues).is_empty(),
            "unexpected errors in sample buddies: {issues:?}"
        );

        for (file, buddy) in &items {
            for id in ["greet", "praise", "try_again", "bye"] {
                assert!(
                    buddy.lines.iter().any(|l| l.id == id),
                    "{} missing line id '{id}'",
                    file.display()
                );
            }
            if file.file_name().and_then(|n| n.to_str()) == Some("ae.toml") {
                let ae_warnings: Vec<_> = warnings_only(&issues)
                    .into_iter()
                    .filter(|w| w.file == *file)
                    .collect();
                assert_eq!(ae_warnings.len(), 1);
                assert!(ae_warnings[0].message_vi.contains("final"));
            } else {
                assert!(
                    warnings_only(&issues).iter().all(|w| w.file != *file),
                    "unexpected warnings for {}",
                    file.display()
                );
            }
        }
    }

    #[test]
    fn missing_greet_or_praise_is_error() {
        let mut without_greet = sample_buddy("θ");
        without_greet.lines.retain(|l| l.id != "greet");
        let issues = validate(&[(PathBuf::from("th.toml"), without_greet)]);
        let errs = errors_only(&issues);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message_vi.contains("greet"));

        let mut without_praise = sample_buddy("θ");
        without_praise.lines.retain(|l| l.id != "praise");
        let issues = validate(&[(PathBuf::from("th.toml"), without_praise)]);
        let errs = errors_only(&issues);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message_vi.contains("praise"));
    }

    #[test]
    fn unknown_symbol_is_error() {
        let unknown = sample_buddy("xyz");
        let issues = validate(&[(PathBuf::from("bad.toml"), unknown)]);
        let errs = errors_only(&issues);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message_vi.contains("xyz"));
    }

    #[test]
    fn duplicate_symbol_is_error() {
        let items = vec![
            (PathBuf::from("first.toml"), sample_buddy("ʃ")),
            (PathBuf::from("second.toml"), sample_buddy("ʃ")),
        ];
        let issues = validate(&items);
        let errs = errors_only(&issues);
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].file, PathBuf::from("second.toml"));
        assert!(errs[0].message_vi.contains("trùng"));
    }

    #[test]
    fn line_longer_than_15_words_is_error_and_15_is_allowed() {
        let mut ok_buddy = sample_buddy("θ");
        ok_buddy.lines[0].en =
            "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen"
                .to_owned();
        let ok_issues = validate(&[(PathBuf::from("ok.toml"), ok_buddy)]);
        assert!(errors_only(&ok_issues).is_empty());

        let mut long_buddy = sample_buddy("θ");
        long_buddy.lines[0].en =
            "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen"
                .to_owned();
        let issues = validate(&[(PathBuf::from("long.toml"), long_buddy)]);
        let errs = errors_only(&issues);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message_vi.contains("16"));
    }

    #[test]
    fn missing_final_position_is_warning_only() {
        let mut buddy = sample_buddy("æ");
        for word in &mut buddy.words {
            if word.position == Position::Final {
                word.position = Position::Medial;
            }
        }
        let issues = validate(&[(PathBuf::from("ae.toml"), buddy)]);
        assert!(errors_only(&issues).is_empty());
        let warns = warnings_only(&issues);
        assert_eq!(warns.len(), 1);
        assert!(warns[0].message_vi.contains("final"));
    }

    #[test]
    fn word_count_outside_4_to_6_is_error() {
        let mut three_words = sample_buddy("ʃ");
        three_words.words.pop();
        assert_eq!(three_words.words.len(), 3);
        let issues = validate(&[(PathBuf::from("three.toml"), three_words)]);
        assert_eq!(errors_only(&issues).len(), 1);

        let mut six_words = sample_buddy("ʃ");
        six_words.words.push(Word {
            en: "shell".to_owned(),
            vi: "vỏ sò".to_owned(),
            position: Position::Initial,
        });
        six_words.words.push(Word {
            en: "wash".to_owned(),
            vi: "rửa".to_owned(),
            position: Position::Final,
        });
        assert_eq!(six_words.words.len(), 6);
        assert!(
            errors_only(&validate(&[(PathBuf::from("six.toml"), six_words.clone())])).is_empty()
        );

        let mut seven_words = six_words;
        seven_words.words.push(Word {
            en: "brush".to_owned(),
            vi: "bàn chải".to_owned(),
            position: Position::Final,
        });
        let issues = validate(&[(PathBuf::from("seven.toml"), seven_words)]);
        assert_eq!(errors_only(&issues).len(), 1);
    }

    #[test]
    fn empty_strings_produce_errors() {
        let mut buddy = sample_buddy("ʃ");
        buddy.name = "   ".to_owned();
        buddy.mouth_tip_vi = String::new();
        buddy.words[0].vi = String::new();
        buddy.lines[0].en = " ".to_owned();
        buddy.minimal_pairs[0][1] = String::new();

        let issues = validate(&[(PathBuf::from("empty.toml"), buddy)]);
        assert_eq!(errors_only(&issues).len(), 5);
    }

    #[test]
    fn load_dir_handles_missing_dir_and_invalid_toml() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp_dir = std::env::temp_dir().join(format!(
            "sound_content_test_{}_{}",
            std::process::id(),
            nanos
        ));

        assert!(matches!(
            load_dir(&temp_dir),
            Err(ContentError::ReadDir { .. })
        ));

        fs::create_dir_all(&temp_dir).unwrap();
        fs::write(temp_dir.join("broken.toml"), "symbol = [unclosed").unwrap();
        let parse_result = load_dir(&temp_dir);
        let _ = fs::remove_dir_all(&temp_dir);
        assert!(matches!(parse_result, Err(ContentError::ParseToml { .. })));
    }
}
