# Thiết kế UI/UX & kiến trúc hệ thống – Sound Island

Bản vẽ trực quan (5 màn hình + sơ đồ kiến trúc): https://claude.ai/artifact/CxMXcVMg1se2t4mY6WRj8X

## Phần 1 – UI/UX

### 1.1 Người dùng
| Ai | Cần gì | Thiết kế đáp ứng |
|---|---|---|
| Bé 4–10 tuổi (có thể chưa biết đọc) | Vui, dễ bấm, có người nói chuyện cùng | Nhân vật lớn, nút to, mọi chữ có loa đọc, ít bước |
| Phụ huynh | Biết con học gì, kiểm soát thời gian, yên tâm an toàn | Góc phụ huynh riêng, khoá bằng phép tính, báo cáo tuần |

### 1.2 Nguyên tắc UX cho trẻ em
- **Nút ≥ 64px** cho bé (tối thiểu 48px ở góc phụ huynh); nút chính (micro) 88–96px, màu cam, luôn ở cùng vị trí dưới đáy.
- **Không cần biết đọc**: biểu tượng + giọng nhân vật hướng dẫn; chữ tiếng Anh kèm phụ đề tiếng Việt nhỏ.
- **Không bao giờ chê**: điểm thấp → nhân vật động viên + gợi ý khẩu hình cụ thể ("há miệng to hơn").
- **Phiên ngắn**: mỗi bài 5–7 phút, thanh tiến độ 7 chấm cho thấy còn bao lâu.
- **Không quảng cáo, không màn hình mua hàng** (giai đoạn miễn phí). Mọi cài đặt và liên kết ra ngoài nằm sau khoá phụ huynh.
- **Trợ năng**: tương phản ≥ 4.5:1, không phân biệt trạng thái chỉ bằng màu (ô "âm khó" có viền, ô "chưa mở" có ổ khoá).

### 1.3 Hệ thống thiết kế (design tokens)
| Token | Giá trị | Dùng cho |
|---|---|---|
| `font.display` | Baloo 2 (700–800) | Tiêu đề, ký hiệu IPA, tên nhân vật |
| `font.body` | Nunito (500–800) | Nội dung; hỗ trợ đầy đủ tiếng Việt |
| `color.sand` | `#FFF6E6` | Nền chính |
| `color.ocean` | `#1E5BB8` | Điều hướng, liên kết, dải bài học hôm nay |
| `color.action` | `#FF8A1F` | Nút micro, âm đang học, bong bóng lời bé |
| `color.leaf` | `#2E9E5B` / `#8CD29B` | Hoàn thành, tiếp tục, âm đã học |
| `color.locked` | `#E8E2D4` | Khu đảo / âm chưa mở |
| `color.ink` | `#1F2A44` | Chữ chính |
| `radius` | 16 / 20 / 28px | Thẻ nhỏ / thẻ / khung lớn |

### 1.4 Danh sách màn hình
1. **Bản đồ đảo (trang chủ)** – lời chào + streak + sao; thẻ "Hôm nay học với…" có nút Play; bản đồ 5 khu đảo với tiến độ; thanh điều hướng 4 mục: Bản đồ · Bảng IPA · Bạn AI · Bố mẹ.
2. **Bài học** – 7 bước: Gặp bạn → Nhìn & nghe → **Bắt chước** → Từ vựng → Trò chơi → Trò chuyện → Phần thưởng. Màn hình bắt chước: nhân vật minh hoạ khẩu hình, ký hiệu IPA cỡ lớn, mẹo khẩu hình, nút Nghe lại / Soi gương (camera trước), thẻ điểm + góp ý, nút micro.
3. **Trò chuyện với Sound Buddy** – bong bóng chat (tiếng Anh + phụ đề Việt), lời bé có điểm từng âm, nút gợi ý câu trả lời, giữ-để-nói, nút "VI" xin gợi ý tiếng Việt, đồng hồ phiên (giới hạn 1–2 phút).
4. **Bảng IPA tương tác** – 44 ô chia 5 nhóm, trạng thái: đã học / đang học / chưa mở / âm khó; chạm để nghe và gặp nhân vật.
5. **Góc phụ huynh** – số liệu tuần, âm cần luyện kèm mẹo cho bố mẹ, nghe lại câu hay nhất (tự xoá sau 7 ngày), cài đặt giới hạn phút, giọng Anh-Anh/Mỹ, mức gợi ý tiếng Việt, báo cáo tuần.

Màn hình phụ (chưa vẽ): khởi động & chọn hồ sơ bé, khoá phụ huynh (phép tính), trò chơi cặp từ tối thiểu, nhận sticker, bộ sưu tập Sound Buddy.

### 1.5 Luồng chính
```
Mở app → chọn hồ sơ bé → Bản đồ
   └─ chạm "Hôm nay học" hoặc một ngôi nhà
        → Bài học (7 bước, AI chấm ở bước 3–5)
        → Trò chuyện tự do 1–2 phút
        → Nhận sticker → Bản đồ (mở khoá âm/khu tiếp theo)
Bố mẹ: nút "Bố mẹ" → giải phép tính → Góc phụ huynh
```

## Phần 2 – Kiến trúc hệ thống (Rust)

### 2.1 Tổng quan
```
┌──────── Điện thoại (crate app, Dioxus) ────────┐       ┌──────────── server (Axum + Tokio) ─────────────┐      ┌─ AI bên ngoài ─┐
│ UI · Ghi âm/phát (cpal, VAD) · SQLite offline  │ HTTPS │ API Gateway: JWT, hồ sơ bé, rate limit,        │      │ STT            │
│ Rive/SVG nhân vật · sound-core (dùng chung)    │──WS──▶│ giới hạn chat/ngày, feature flag/entitlements  │─────▶│ LLM (Claude)   │
└────────────────────────────────────────────────┘       │  ├ Conversation Orchestrator (STT→lọc→LLM→TTS) │      │ TTS            │
                                                         │  ├ Pronunciation Service (điểm từng âm vị)     │      │ Chấm phát âm   │
                                                         │  └ Progress & ôn tập (spaced repetition)       │      │ FCM / APNs     │
                                                         └───────────┬───────────────────┬────────────────┘      └────────────────┘
                                                              PostgreSQL (SQLx)    Object storage (S3/R2)
```
Giai đoạn đầu: **một binary `server`** chạy trên 1 VPS, các "dịch vụ" là module Rust; tách ra khi cần mở rộng.

### 2.2 Cấu trúc Cargo workspace
| Crate | Trạng thái | Nội dung |
|---|---|---|
| `core` (`sound-core`) | ✅ có | 44 âm IPA, nhóm, độ khó, thứ tự học, Sound Buddy; thêm dần: `Lesson`, thuật toán ôn tập |
| `server` (`sound-server`) | ✅ khung | Axum; sẽ thêm module `auth`, `chat`, `pronunciation`, `progress`, `ai` (client STT/LLM/TTS) |
| `app` | ⏳ | Dioxus mobile; màn hình theo mục 1.4; gọi server qua `reqwest` + WebSocket |
| `content/` | ⏳ | File TOML mỗi Sound Buddy (persona, mẹo khẩu hình, từ vựng, câu thoại cố định) |

### 2.3 API
REST (JSON):
| Method | Đường dẫn | Mô tả |
|---|---|---|
| GET | `/health` | Kiểm tra sống ✅ |
| GET | `/phonemes` | 44 âm theo thứ tự học ✅ |
| GET | `/islands` | Bản đồ 5 khu và âm ✅ |
| GET | `/buddies/{symbol}` | Thông tin nhân vật ✅ |
| POST | `/auth/login` | Phụ huynh đăng nhập → JWT |
| GET/POST | `/children` | Danh sách / tạo hồ sơ bé |
| GET | `/children/{id}/progress` | Tiến độ, âm yếu, bài cần ôn |
| POST | `/children/{id}/attempts` | Gửi audio luyện âm → điểm từng âm vị |
| GET | `/children/{id}/report?week=` | Báo cáo tuần cho phụ huynh |

WebSocket `/children/{id}/chat?buddy=æ` (hội thoại):
```
app → server : {"type":"audio_chunk","data":"<base64 PCM 16kHz>"} … {"type":"end_turn"}
server → app : {"type":"transcript","text":"An apple!","scores":{"æ":91,"l":74}}
server → app : {"type":"reply_text","en":"Yes! A big red apple.","vi":"Đúng rồi!"}
server → app : {"type":"reply_audio","data":"<base64>"} … {"type":"reply_end"}
server → app : {"type":"session_end","reason":"time_limit"}
```

### 2.4 Mô hình dữ liệu (PostgreSQL)
| Bảng | Cột chính |
|---|---|
| `parents` | id, email, password_hash, created_at |
| `entitlements` | parent_id, plan (`free` mặc định), features JSONB, valid_until – *chưa dùng, sẵn cho thanh toán sau* |
| `children` | id, parent_id, nickname, age, accent (`us`/`uk`), vi_hint_level, daily_minutes |
| `phoneme_progress` | child_id, symbol, best_score, last_score, attempts, next_review_at |
| `sessions` | id, child_id, buddy, started_at, seconds, chat_turns |
| `daily_usage` | child_id, date, minutes, chat_turns (để giới hạn chi phí AI) |
| `best_clips` | child_id, object_key, score, expires_at (tự xoá sau 7 ngày) |

Không lưu nội dung hội thoại; audio thô xoá ngay sau khi chấm (trừ "câu hay nhất" phụ huynh bật).

### 2.5 An toàn & chi phí
- API key AI chỉ ở server (biến môi trường), app không bao giờ có key.
- Lọc đầu vào (STT) và đầu ra (LLM) theo danh sách chủ đề cho trẻ; system prompt cấm hỏi thông tin cá nhân.
- Tuân thủ COPPA / GDPR-K: chỉ phụ huynh tạo tài khoản, bé dùng biệt danh.
- Chi phí: TTS câu cố định dựng sẵn lên object storage; giới hạn lượt chat/ngày/bé qua `daily_usage`; cache phản hồi phổ biến.

### 2.6 Thứ tự xây dựng đề xuất
1. `sound-core`: `Lesson`, thuật toán ôn tập + test.
2. `server`: Postgres + auth + hồ sơ bé + tiến độ.
3. `server`: endpoint chấm phát âm (1 nhà cung cấp).
4. `server`: WebSocket hội thoại (STT → Claude → TTS) cho 3 Sound Buddy đầu.
5. `app` Dioxus: Bản đồ → Bài học → Chat → Góc phụ huynh.
