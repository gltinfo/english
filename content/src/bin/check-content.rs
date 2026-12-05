//! CLI tool to load and validate Sound Buddy TOML files in a directory.

use std::path::PathBuf;
use std::process::ExitCode;

use sound_content::{load_dir, validate, Level};

fn main() -> ExitCode {
    let Some(dir) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("Cách dùng: check-content <thư-mục-buddies>");
        return ExitCode::FAILURE;
    };

    let items = match load_dir(&dir) {
        Ok(items) => items,
        Err(err) => {
            eprintln!("Lỗi đọc nội dung: {err}");
            return ExitCode::FAILURE;
        }
    };

    let issues = validate(&items);
    let mut error_count = 0usize;
    let mut warning_count = 0usize;

    for issue in &issues {
        let tag = match issue.level {
            Level::Error => {
                error_count += 1;
                "ERROR"
            }
            Level::Warning => {
                warning_count += 1;
                "WARN"
            }
        };
        println!("[{tag}] {}: {}", issue.file.display(), issue.message_vi);
    }

    println!(
        "Đã kiểm tra {} file: {error_count} lỗi, {warning_count} cảnh báo.",
        items.len()
    );

    if error_count > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
