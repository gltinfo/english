# Prompt giao việc Sprint 1 cho Gemini Pro

Thứ tự đề xuất: **T0.3 → T0.4 → T0.5 → T1.1 → T1.2 → T1.3**, song song làm 2 thử nghiệm **T3.0** và **T4.1**.
Mỗi việc: mở cuộc trò chuyện (đã dán [bối cảnh chung](00-boi-canh-chung.md)), dán prompt, đính kèm file ghi trong prompt **phiên bản mới nhất** trên nhánh. Xong một việc → chạy kiểm tra → commit → sang việc tiếp theo.

---

## T0.3 – CI GitHub Actions

```text
Việc T0.3: Thêm CI GitHub Actions.

Đính kèm: Cargo.toml (workspace).

Yêu cầu:
- File .github/workflows/ci.yml, chạy khi push và pull_request vào mọi nhánh.
- 1 job trên ubuntu-latest: checkout → cài Rust stable kèm rustfmt, clippy → cache (Swatinem/rust-cache) → `cargo fmt --all --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo test --workspace`.
- Đặt `CARGO_TERM_COLOR: always`, `RUSTFLAGS: -D warnings`.
- Chừa sẵn (comment) chỗ thêm service postgres:16 cho việc T2.8 sau này, KHÔNG bật bây giờ.
- Dùng action có version cụ thể (ví dụ @v4); nêu rõ nếu bạn không chắc version mới nhất.

Xong khi: file YAML hợp lệ, workflow chạy xanh trên code hiện tại.
```

## T0.4 – Cấu hình & log

```text
Việc T0.4: Cấu hình từ biến môi trường và log có cấu trúc cho sound-server.

Đính kèm: server/Cargo.toml, server/src/main.rs, Cargo.toml.

Yêu cầu:
- Module server/src/config.rs: struct `Config { addr: SocketAddr, database_url: Option<String>, log_format: LogFormat (Pretty|Json), anthropic_api_key: Option<SecretString-like> }`, hàm `Config::from_env() -> Result<Config, ConfigError>`.
  - Biến: ADDR (mặc định 0.0.0.0:3000), DATABASE_URL (tuỳ chọn, chưa dùng), LOG_FORMAT (pretty|json, mặc định pretty), ANTHROPIC_API_KEY (tuỳ chọn).
  - API key không bao giờ được in ra khi Debug/log: tự viết newtype có `impl Debug` trả "***" (không cần thêm crate `secrecy` nếu không cần).
  - Hỗ trợ file .env khi dev bằng `dotenvy` (không lỗi nếu không có file).
- Khởi tạo `tracing` + `tracing-subscriber` (EnvFilter, mặc định `info,sound_server=debug`), định dạng theo LOG_FORMAT.
- Thêm `tower-http` TraceLayer cho mọi request.
- Tách `fn app() -> Router` ra để test được; giữ nguyên 4 route hiện có.
- Thêm file .env.example ở gốc repo (không có giá trị bí mật).
- Unit test cho `Config::from_env` (ADDR sai định dạng → lỗi; LOG_FORMAT lạ → lỗi; mặc định đúng). Lưu ý test đụng biến môi trường chạy song song – hãy tách hàm nhận một closure/HashMap thay vì đọc env trực tiếp để test không phụ thuộc nhau.
- Test tích hợp nhẹ: gọi `app()` bằng `tower::ServiceExt::oneshot` cho `/health` trả 200 "ok" và `/phonemes` trả 44 phần tử.

Xong khi: cargo test qua; chạy server thấy log mỗi request; Debug của Config không lộ key.
```

## T0.5 – Postgres cho môi trường dev

```text
Việc T0.5: Docker Compose cho Postgres khi phát triển.

Đính kèm: .env.example (từ T0.4), README.md.

Yêu cầu:
- docker-compose.yml ở gốc: service `db` dùng postgres:16-alpine, user/password/db = sound/sound/sound_island, cổng 5432, volume có tên, healthcheck bằng pg_isready.
- Cập nhật .env.example: DATABASE_URL=postgres://sound:sound@localhost:5432/sound_island
- Thêm mục "Chạy Postgres khi dev" vào README (tiếng Việt, 3–5 dòng lệnh).
- Không thêm migration hay code Rust (đó là T2.1).

Xong khi: `docker compose up -d db` rồi `psql "$DATABASE_URL" -c 'select 1'` chạy được.
```

## T1.1 – Model bài học 7 bước

```text
Việc T1.1: Thêm model bài học vào sound-core.

Đính kèm: core/src/lib.rs, core/Cargo.toml.

Yêu cầu:
- Tách core/src/lib.rs thành module: `phoneme` (giữ nguyên nội dung hiện tại), `buddy`, `lesson`; lib.rs re-export để API cũ (sound_core::PHONEMES, sound_core::phoneme(), ...) không đổi. Toàn bộ 5 test cũ phải còn và vẫn qua.
- Module `lesson`:
  - `enum LessonStep { Meet, LookListen, Imitate, Vocabulary, Game, Chat, Reward }` với `const ALL: [LessonStep; 7]`, `fn title_vi(self) -> &'static str` ("Gặp bạn", "Nhìn & nghe", "Bắt chước", "Từ vựng", "Trò chơi", "Trò chuyện", "Phần thưởng"), `fn needs_ai(self) -> bool` (true cho Imitate, Vocabulary, Game, Chat – các bước bé phải nói), `fn needs_network(self) -> bool` (chỉ Chat).
  - `struct Lesson { phoneme: &'static Phoneme, buddy: Option<&'static SoundBuddy>, words: Vec<&'static str>, steps: [LessonStep; 7] }`.
  - `fn lesson_for(symbol: &str) -> Option<Lesson>`: lấy từ vựng từ `Phoneme.examples`.
  - `struct LessonProgress { current: usize, scores: [Option<u8>; 7] }` với `start()`, `current_step()`, `record_score(score: u8) -> Result<(), LessonError>` (điểm 0–100, >100 là lỗi), `advance() -> Option<LessonStep>` (None khi đã xong), `is_complete()`, `average_score()` (chỉ tính các bước có điểm).
  - Mọi kiểu public derive Debug, Clone, Serialize (và PartialEq khi hợp lý).
- `sound-core` vẫn chỉ phụ thuộc serde.
- Test: đi hết 7 bước; advance sau bước cuối; điểm 101 bị từ chối; average_score khi chưa có điểm = None; lesson_for("xyz") = None; lesson_for("æ") có buddy Anna.

Xong khi: cargo test --workspace qua, API cũ không đổi.
```

## T1.2 – Thuật toán ôn tập ngắt quãng

```text
Việc T1.2: Thuật toán ôn tập ngắt quãng trong sound-core (module `review`).

Đính kèm: core/src/ (sau T1.1).

Yêu cầu:
- Không dùng crate ngày giờ. Thời gian tính bằng `Day(u32)` = số ngày kể từ một mốc (app/server tự quy đổi).
- `struct ReviewState { repetitions: u32, interval_days: u32, ease: f32, due: Day, last_score: Option<u8> }`, `ReviewState::new(today)` → due = today, ease = 2.5.
- `fn review(state: &ReviewState, score: u8, today: Day) -> ReviewState` dựa trên SM-2 rút gọn:
  - Đổi điểm phát âm 0–100 sang quality 0–5: <40→1, 40–59→2, 60–69→3, 70–84→4, ≥85→5.
  - quality < 3: repetitions = 0, interval = 1 ngày (ôn lại ngày mai).
  - quality ≥ 3: lần 1 → 1 ngày, lần 2 → 3 ngày, sau đó interval = round(interval × ease); cập nhật ease theo công thức SM-2, kẹp trong [1.3, 2.8]; interval tối đa 60 ngày (trẻ em quên nhanh).
  - due = today + interval.
- `fn due_today<'a>(states: impl IntoIterator<Item = (&'a str, &'a ReviewState)>, today: Day, limit: usize) -> Vec<&'a str>`: trả về ký hiệu âm đến hạn, ưu tiên quá hạn lâu nhất, rồi điểm thấp nhất; tối đa `limit`.
- Giải thích ngắn (3–5 dòng) vì sao chọn các ngưỡng trên cho trẻ em.
- Test: điểm thấp → mai ôn; chuỗi 85,85,85 → interval 1,3,~8; ease không vượt biên; interval không quá 60; due_today sắp xếp đúng và tôn trọng limit; điểm >100 xử lý thế nào (chọn: kẹp về 100, ghi rõ).

Xong khi: test qua, có doc comment cho mọi hàm public.
```

## T1.3 – Định dạng nội dung Sound Buddy (TOML)

```text
Việc T1.3: Crate mới `sound-content` (thư mục content/) – đọc và kiểm tra file TOML nội dung Sound Buddy.

Đính kèm: Cargo.toml, core/src/ (sau T1.1), docs/y-tuong-san-pham.md.

Yêu cầu:
- Thư mục dữ liệu: content/buddies/<tên-ascii>.toml (ví dụ ae.toml cho /æ/). Mỗi file:
  symbol = "æ"
  name = "Anna Cá Sấu"
  personality = "..."        # dùng cho system prompt LLM
  mouth_tip_vi = "..."
  voice = "child_friendly_female_1"   # mã giọng TTS, chuỗi tự do
  [[words]] en = "apple"  vi = "quả táo"  position = "initial"   # initial|medial|final
  [[lines]] id = "greet"  en = "Hi! I'm Anna..."  vi = "..."      # câu thoại cố định để dựng TTS sẵn
  minimal_pairs = [["cat","cut"], ["bad","bed"]]                 # tuỳ chọn
- Crate `sound-content` phụ thuộc: sound-core, serde, toml, thiserror. Cung cấp:
  - `struct BuddyContent` (+ các struct con) derive Deserialize, Serialize, Debug, Clone.
  - `fn load_dir(path: &Path) -> Result<Vec<BuddyContent>, ContentError>`
  - `fn validate(items: &[BuddyContent]) -> Vec<ValidationIssue>` kiểm tra: symbol có trong sound_core::PHONEMES; không trùng symbol; 4–6 words; có đủ 3 vị trí initial/medial/final (cảnh báo, không phải lỗi, nếu thiếu); có line id "greet" và "praise"; câu `en` trong lines ≤ 15 từ; chuỗi không rỗng. Mỗi issue có file, mức (Error|Warning), thông điệp tiếng Việt.
  - Binary nhỏ `cargo run -p sound-content --bin check-content -- content/buddies` in danh sách lỗi, exit code 1 nếu có Error.
- Viết sẵn 3 file mẫu cho /æ/ (Anna Cá Sấu), /θ/ (Theo Rắn Lè Lưỡi), /ʃ/ (Shushu Thư Viện) dựa trên tài liệu ý tưởng; câu tiếng Anh mức A0–A1, giọng vui, an toàn cho trẻ.
- Test: 3 file mẫu hợp lệ; file thiếu "greet" → Error; symbol lạ → Error; câu 16 từ → Error; thiếu vị trí final → Warning.

Xong khi: check-content trên 3 file mẫu trả exit 0; test qua.
```

## T3.0 ⚠️ – Thử nghiệm chấm phát âm giọng trẻ em Việt

```text
Việc T3.0 (thử nghiệm, code có thể bỏ đi sau): So sánh dịch vụ chấm phát âm / nhận giọng cho trẻ em Việt Nam.

Đính kèm: docs/thiet-ke-ui-ux-va-kien-truc.md.

Bối cảnh: mình sẽ tự ghi ~30 mẫu audio (WAV 16 kHz mono) của 3–5 bé đọc các từ trong 10 âm MVP, đặt tên `<bé>_<từ>_<lần>.wav`, kèm file labels.csv (file, từ đúng, giáo viên chấm 1–5).

Yêu cầu:
1. Trước khi code: bảng so sánh ngắn (≤ 1 trang) giữa Azure Pronunciation Assessment, SpeechAce, và cách tự làm bằng Whisper + đối chiếu âm vị: có chấm được ở mức âm vị không, có hỗ trợ giọng trẻ em không, giá ước tính /1000 lượt, độ trễ, yêu cầu dữ liệu (lưu trữ, quyền riêng tư trẻ em). Đánh dấu rõ chỗ nào bạn không chắc chắn để mình tự kiểm tra trên trang chính thức.
2. Tool Rust `tools/asr-bench` (binary, anyhow + reqwest + tokio + csv + serde): đọc labels.csv, gửi từng file tới các nhà cung cấp được bật bằng biến môi trường (AZURE_SPEECH_KEY + AZURE_SPEECH_REGION, SPEECHACE_KEY), ghi kết quả ra results.csv: file, provider, điểm tổng, điểm từng âm vị (JSON), độ trễ ms, lỗi.
   - Mỗi nhà cung cấp là một impl của trait `Scorer`; thiếu key thì bỏ qua nhà cung cấp đó.
   - Không lưu audio lên đâu khác ngoài gọi API.
3. Script nhỏ (Rust hoặc mô tả công thức bảng tính) tính tương quan Spearman giữa điểm dịch vụ và điểm giáo viên, theo từng nhà cung cấp.
4. Hướng dẫn chạy từng bước.

Xong khi: chạy tool trên thư mục mẫu ra results.csv; có bảng so sánh để mình chọn nhà cung cấp.
```

## T4.1 ⚠️ – Thử nghiệm Dioxus trên điện thoại

```text
Việc T4.1 (thử nghiệm): Chứng minh Dioxus làm được app điện thoại cho dự án.

Đính kèm: Cargo.toml, server/src/main.rs, docs/thiet-ke-ui-ux-va-kien-truc.md.

Yêu cầu:
- Crate mới `app` (thư mục app/, package `sound-app`) dùng Dioxus bản ổn định mới nhất cho mobile; ghi rõ phiên bản và lệnh cài `dioxus-cli`. Nếu bạn không chắc API của phiên bản đó, nói rõ.
- 1 màn hình: nút tròn lớn màu cam #FF8A1F (96px) "Giữ để nói":
  - Giữ → ghi âm micro (16 kHz mono PCM); thả → gửi audio qua WebSocket tới server.
  - Server: thêm route thử nghiệm `GET /ws/echo` (feature cargo `spike`, mặc định tắt) nhận audio, trả lại nguyên văn.
  - App phát lại audio nhận được; hiển thị độ trễ khứ hồi (ms).
- Xin quyền micro đúng cách trên Android (AndroidManifest RECORD_AUDIO) và iOS (NSMicrophoneUsageDescription, tiếng Việt).
- Ghi âm: nêu rõ chọn `cpal` hay API nền tảng và vì sao; nếu cpal chưa chạy được trên iOS/Android với Dioxus, đề xuất cách thay thế cụ thể.
- Tài liệu app/README.md: cài toolchain (Android SDK/NDK, Xcode), lệnh chạy trên máy ảo và máy thật, các lỗi thường gặp.
- Cuối câu trả lời: đánh giá rủi ro (thấp/vừa/cao) cho từng phần: build Android, build iOS, ghi âm, phát âm, WebSocket, hoạt hình SVG/CSS. Nếu rủi ro cao, mô tả phương án dự phòng "lõi Rust + giao diện Flutter qua flutter_rust_bridge" cần thay đổi gì.

Xong khi: trên 1 máy Android thật, giữ nút nói → nghe lại giọng mình, thấy số ms.
```
