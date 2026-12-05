# Phân chia công việc (Task Breakdown) – Sound Island MVP

Phạm vi MVP: **10 âm đầu tiên, 3 Sound Buddy nói chuyện được, chấm phát âm, góc phụ huynh cơ bản**, miễn phí, chưa có thanh toán.
Căn cứ: [ý tưởng](y-tuong-san-pham.md) · [thiết kế UI/UX & kiến trúc](thiet-ke-ui-ux-va-kien-truc.md).

Ước lượng tính bằng **ngày công của 1 lập trình viên**. Trạng thái: ✅ xong · ⬜ chưa làm. ⚠️ = việc có rủi ro cao, nên làm sớm.

---

## M0 – Nền tảng
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T0.1 | Cargo workspace + `sound-core` (44 âm, thứ tự học, buddy) | `cargo test` qua | ✅ | – |
| T0.2 | Khung `server` Axum (`/health`, `/phonemes`, `/islands`, `/buddies`) | Gọi được bằng curl | ✅ | T0.1 |
| T0.3 | CI GitHub Actions: `fmt`, `clippy -D warnings`, `test` | PR chạy CI xanh | 0.5 | – |
| T0.4 | Cấu hình (biến môi trường) + log bằng `tracing` | Server đọc `DATABASE_URL`, `ADDR`, key AI từ env | 0.5 | T0.2 |
| T0.5 | `docker-compose` cho Postgres khi dev | `docker compose up` có DB | 0.5 | – |

## M1 – Lõi nội dung (`sound-core`, `content/`)
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T1.1 | Model `Lesson` + 7 `LessonStep` | Tạo được bài học cho 1 âm từ dữ liệu, có test | 1 | T0.1 |
| T1.2 | Thuật toán ôn tập ngắt quãng (kiểu SM-2 đơn giản) | Test: điểm thấp → ôn sớm, điểm cao → giãn ra | 1.5 | T1.1 |
| T1.3 | Định dạng TOML cho Sound Buddy + bộ nạp + kiểm tra lỗi | Thiếu trường / sai ký hiệu âm → báo lỗi rõ ràng | 1.5 | T0.1 |
| T1.4 | Viết nội dung 10 âm MVP: persona, mẹo khẩu hình, 4–6 từ, câu thoại cố định | 10 file TOML qua bộ kiểm tra; giáo viên duyệt | 3 | T1.3 |
| T1.5 | Luật mở khoá âm/khu đảo | Test: học xong âm N thì mở âm N+1 | 1 | T1.1 |

## M2 – Backend (`server`)
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T2.1 | Migration SQLx cho 7 bảng (parents, entitlements, children, phoneme_progress, sessions, daily_usage, best_clips) | `sqlx migrate run` chạy được trên DB trống | 1 | T0.5 |
| T2.2 | Phụ huynh đăng ký/đăng nhập (argon2 + JWT) | Sai mật khẩu → 401; token hết hạn → 401 | 2 | T2.1 |
| T2.3 | CRUD hồ sơ bé | Phụ huynh chỉ thấy bé của mình | 1 | T2.2 |
| T2.4 | API tiến độ + lưu lượt luyện | `GET /children/{id}/progress` trả về âm yếu và bài cần ôn | 1.5 | T2.3, T1.2 |
| T2.5 | Giới hạn phút học / lượt chat mỗi ngày (middleware) | Vượt giới hạn → 429 kèm thông báo thân thiện | 1 | T2.1 |
| T2.6 | Entitlements + feature flag (mặc định `free`, mở hết) | Có sẵn chỗ để bật thanh toán, chưa chặn gì | 0.5 | T2.1 |
| T2.7 | API báo cáo tuần | Trả về số liệu đúng như màn Góc phụ huynh | 1 | T2.4 |
| T2.8 | Integration test với DB thật (`sqlx::test`) | CI chạy test có Postgres | 1.5 | T2.2–T2.5 |

## M3 – AI: chấm phát âm & hội thoại
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T3.0 ⚠️ | **Thử nghiệm**: STT + chấm phát âm với giọng trẻ em Việt (Azure vs SpeechAce vs Whisper) | Báo cáo độ chính xác trên ~30 mẫu ghi âm, chọn nhà cung cấp | 2 | – |
| T3.1 | Trait `Stt`, `Llm`, `Tts`, `PronunciationScorer` + bản mock | Viết test được mà không gọi API thật | 1 | T0.4 |
| T3.2 | Client chấm phát âm (nhà cung cấp đã chọn) | Trả về điểm từng âm vị cho 1 file audio | 2 | T3.0, T3.1 |
| T3.3 | `POST /children/{id}/attempts`: chấm → lưu → câu góp ý | Điểm < 70 → góp ý đúng mẹo khẩu hình của âm đó | 1.5 | T3.2, T2.4 |
| T3.4 | Client STT | Chuyển audio thành chữ, có timeout + thử lại | 1 | T3.1 |
| T3.5 | Client Claude + dựng prompt persona từ TOML (từ vựng, âm yếu, mức tiếng Việt) | Trả lời ≤ 15 từ, đúng vai nhân vật (kiểm bằng bộ câu mẫu) | 2 | T3.1, T1.3 |
| T3.6 | Bộ lọc an toàn đầu vào/đầu ra | Bộ test câu nhạy cảm đều bị chặn hoặc lái sang chủ đề khác | 1.5 | T3.5 |
| T3.7 | Client TTS + cache audio câu cố định lên object storage | Câu cố định không gọi TTS lần 2 | 1.5 | T3.1 |
| T3.8 | WebSocket `/children/{id}/chat` + điều phối STT → lọc → LLM → TTS | Hội thoại 5 lượt chạy được từ đầu đến cuối với client thử | 3 | T3.4–T3.7, T2.5 |
| T3.9 | Đo và tối ưu độ trễ (stream từng phần) | Trung vị < 1,5 giây mỗi lượt | 2 | T3.8 |

## M4 – App điện thoại (Dioxus)
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T4.1 ⚠️ | **Thử nghiệm**: build Dioxus lên Android + iOS, ghi âm micro, phát audio, gọi WebSocket | App mẫu ghi âm → gửi server → phát lại trên máy thật | 3 | – |
| T4.2 | Theme (màu, font, bo góc) + component dùng chung: nút lớn, nút loa, thẻ, thanh tiến độ | Trang demo component | 2 | T4.1 |
| T4.3 | Màn Bản đồ đảo | Đúng thiết kế; khu đảo khoá/mở theo tiến độ | 2 | T4.2, T2.4 |
| T4.4 | Màn Bài học 7 bước (gồm soi gương bằng camera trước) | Đi hết 7 bước cho 1 âm, điểm từ server | 4 | T4.2, T3.3 |
| T4.5 | Màn Trò chuyện: giữ-để-nói, bong bóng, điểm từng âm, nút VI | Hội thoại 1–2 phút với Anna trên máy thật | 3 | T4.1, T3.8 |
| T4.6 | Màn Bảng IPA | 44 ô đúng trạng thái; chạm → nghe âm | 1.5 | T4.2 |
| T4.7 | Góc phụ huynh + khoá phép tính + đăng nhập | Xem báo cáo, đổi cài đặt, lưu lên server | 3 | T2.2, T2.7 |
| T4.8 | Lưu offline (SQLite) + đồng bộ khi có mạng | Mất mạng vẫn học bài đã tải; có mạng thì tự đồng bộ | 2 | T4.4 |
| T4.9 | Hoạt hình nhân vật (Rive/SVG) nhép miệng theo audio | 3 nhân vật MVP chuyển động khi nói | 3 | T4.2, T5.2 |
| T4.10 | Màn phụ: chọn hồ sơ bé, nhận sticker, bộ sưu tập Sound Buddy | Đúng thiết kế T5.1 | 2 | T5.1 |

## M5 – Thiết kế & nội dung
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T5.1 | Vẽ các màn còn thiếu (chọn hồ sơ, khoá phụ huynh, trò chơi cặp từ, sticker, bộ sưu tập) | Có trên canvas thiết kế | 1.5 | – |
| T5.2 | Vẽ 3 nhân vật + 10 ngôi nhà (họa sĩ) | File Rive/SVG bàn giao | thuê ngoài | – |
| T5.3 | Ghi âm / tạo TTS câu cố định cho 10 âm | Audio có trên object storage | 1 | T1.4, T3.7 |

## M6 – Phát hành beta
| ID | Việc | Xong khi | Ước lượng | Phụ thuộc |
|---|---|---|---|---|
| T6.1 | Triển khai lên VPS (Docker + HTTPS), sao lưu DB hằng ngày | Server công khai, có backup | 1.5 | M2 |
| T6.2 | Giám sát: log lỗi, số bé hoạt động, **chi phí AI mỗi người dùng** | Bảng số liệu đơn giản | 1 | T6.1 |
| T6.3 | Chính sách quyền riêng tư (COPPA/GDPR-K), hồ sơ store mục Trẻ em | Nộp được TestFlight + Google Play nội bộ | 2 | – |
| T6.4 | Beta với 10–20 gia đình | Thu phản hồi, đo tỉ lệ quay lại | 5 | Tất cả ở trên |
| T6.5 | Sửa lỗi sau beta | Hết lỗi nghiêm trọng | 5 | T6.4 |

---

## Tổng ước lượng
| Mốc | Ngày công |
|---|---|
| M0 (còn lại) | 1.5 |
| M1 | 8 |
| M2 | 9.5 |
| M3 | 17.5 |
| M4 | 25.5 |
| M5 | 2.5 (+ họa sĩ) |
| M6 | 14.5 |
| **Tổng** | **≈ 79 ngày** |

1 người: khoảng 16 tuần. **2 người** (1 backend/AI, 1 app): khoảng **9–10 tuần**, khớp với kế hoạch MVP.

## Kế hoạch sprint (2 tuần/sprint, 2 người)
| Sprint | Backend / AI | App / Thiết kế |
|---|---|---|
| S1 | T0.3–T0.5, T1.1–T1.3, **T3.0** | **T4.1**, T5.1, đặt họa sĩ T5.2 |
| S2 | T2.1–T2.6, T3.1–T3.3 | T4.2, T4.3, T4.6 |
| S3 | T3.4–T3.8, T1.5 | T4.4, T1.4 (nội dung) |
| S4 | T3.9, T2.7, T2.8, T5.3 | T4.5, T4.7, T4.9 |
| S5 | T6.1–T6.3 | T4.8, T4.10 → beta T6.4 |
| S6 | T6.5 | T6.5 |

Hai thử nghiệm ⚠️ (T3.0, T4.1) nằm ở S1: nếu chấm giọng trẻ em kém hoặc Dioxus mobile không ghi âm được thì đổi hướng sớm (phương án dự phòng cho app: lõi Rust + giao diện Flutter qua `flutter_rust_bridge`).

## Để sau MVP
- **Thanh toán** (khi app ổn định và đủ người dùng): In-App Purchase App Store / Google Play, xác minh hoá đơn ở server, nối vào `entitlements` (T2.6).
- **V1**: đủ 44 âm và 44 nhân vật, trò chơi cặp từ tối thiểu, cá nhân hoá ôn tập.
- **V2**: phonics (âm → chữ viết), truyện có AI kể cùng, chế độ lớp học cho giáo viên.
