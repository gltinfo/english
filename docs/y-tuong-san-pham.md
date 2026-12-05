# Sound Island – Đảo Âm Thanh: ý tưởng sản phẩm

App điện thoại dạy trẻ em (4–10 tuổi) phát âm tiếng Anh theo **44 âm IPA**; mỗi âm có một nhân vật AI biết nói chuyện với bé.

## 1. Tên & concept
- Tên tạm: **"Sound Island – Đảo Âm Thanh"**.
- Bé là nhà thám hiểm đi qua một quần đảo. Mỗi âm IPA là **một ngôi nhà có một "Sound Buddy"** (bạn âm thanh) – nhân vật hoạt hình do AI điều khiển, nói chuyện được bằng giọng nói.
- Ví dụ: /æ/ = **Anna Cá Sấu** ("æ… như khi há miệng to cắn táo – apple!"), /θ/ = **Theo Rắn Lè Lưỡi** (đặt lưỡi giữa răng), /ʃ/ = **Shushu Thư Viện** ("shhh!").

## 2. Cấu trúc nội dung (theo bảng IPA)
| Khu đảo | Nhóm âm | Số âm |
|---|---|---|
| Rừng Nguyên Âm Ngắn | /ɪ/ /e/ /æ/ /ʌ/ /ɒ/ /ʊ/ /ə/ | 7 |
| Biển Nguyên Âm Dài | /iː/ /ɑː/ /ɔː/ /uː/ /ɜː/ | 5 |
| Núi Nguyên Âm Đôi | /eɪ/ /aɪ/ /ɔɪ/ /aʊ/ /əʊ/ /ɪə/ /eə/ /ʊə/ | 8 |
| Làng Phụ Âm Cặp (vô thanh/hữu thanh) | /p b/ /t d/ /k g/ /f v/ /θ ð/ /s z/ /ʃ ʒ/ /tʃ dʒ/ | 16 |
| Thung Lũng Phụ Âm Khác | /m n ŋ h l r w j/ | 8 |

- Thứ tự học **không theo bảng chữ** mà theo độ dễ + mức khác biệt với tiếng Việt: bắt đầu âm dễ (/m/, /p/, /æ/…), sau đó tới âm khó với trẻ Việt (/θ ð/, /ʃ ʒ/, /r/, âm cuối /s/ /t/ /d/, nguyên âm dài–ngắn /ɪ/–/iː/).
- Có chế độ **"Bảng IPA tương tác"**: chạm vào ô bất kỳ để nghe âm, xem khẩu hình, gặp Sound Buddy.

## 3. Một bài học cho mỗi âm (5–7 phút)
1. **Gặp bạn** – Sound Buddy chào bé bằng tên, kể câu chuyện ngắn có âm đó lặp lại.
2. **Nhìn & nghe** – video/animation khẩu hình miệng–lưỡi (mặt cắt đơn giản), bé xem camera trước để soi miệng mình cạnh nhân vật (gương ảo).
3. **Bắt chước** – bé nói âm đơn → AI chấm phát âm, nhân vật phản hồi thân thiện ("Gần rồi! Thè lưỡi ra thêm chút nữa nhé").
4. **Từ vựng** – 4–6 từ có âm đó kèm hình (apple, cat, hat… cho /æ/), có từ chứa âm ở đầu/giữa/cuối.
5. **Trò chơi** – phân biệt cặp tối thiểu (ship/sheep, think/sink), "bắt bóng âm thanh", tô màu khi nói đúng.
6. **Trò chuyện tự do với AI** – 1–2 phút hội thoại mở, nhân vật hỏi câu đơn giản buộc bé dùng từ vừa học ("What's red and round? An a–pple!").
7. **Phần thưởng** – sticker, mở khóa đồ trang trí cho ngôi nhà nhân vật.

## 4. Phần AI (lõi khác biệt)
- **Nhân vật hội thoại**: LLM (ví dụ Claude, model mới nhất) với system prompt riêng cho mỗi Sound Buddy: tính cách, âm mục tiêu, danh sách từ, cấp độ của bé, luật an toàn trẻ em. Câu trả lời ngắn (≤15 từ), từ vựng cấp A0–A1, có thể chen tiếng Việt khi bé bối rối (phụ huynh chọn tỉ lệ Anh/Việt).
- **Giọng nói**: STT nhận giọng trẻ em (Whisper / Azure Speech / Google) → LLM → TTS giọng hoạt hình riêng cho từng nhân vật (ElevenLabs/Azure Neural). Mục tiêu độ trễ < 1,5 giây.
- **Chấm phát âm ở mức âm vị**: Azure Pronunciation Assessment hoặc SpeechAce (trả điểm từng phoneme) → đưa kết quả vào prompt để nhân vật góp ý đúng âm sai.
- **Cá nhân hóa**: lưu "bản đồ âm" của bé (âm nào yếu) → AI tự gợi ý ôn tập lặp lại ngắt quãng, nhân vật cũ "ghé thăm" nhắc lại.
- **An toàn**: lọc nội dung vào/ra, không thu thập thông tin cá nhân qua hội thoại, ghi âm xử lý xong xóa (tuân thủ COPPA/GDPR-K), giới hạn thời gian dùng.

## 5. Dành cho phụ huynh
- Dashboard: âm đã học, điểm phát âm theo thời gian, nghe lại đoạn bé nói hay nhất.
- Cài đặt: giới hạn phút/ngày, giọng Anh-Anh / Anh-Mỹ, tỉ lệ tiếng Việt hỗ trợ.
- Báo cáo tuần qua thông báo/Zalo.

## 6. Gamification
- Bản đồ đảo mở dần, chuỗi ngày học (streak) dạng "tưới cây".
- Sưu tập 44 Sound Buddy như bộ thẻ; thẻ "vàng" khi phát âm đạt ≥ 90%.
- Chế độ chơi cùng bố mẹ: thi đọc cặp từ tối thiểu.

## 7. Kỹ thuật đề xuất (MVP) – toàn bộ bằng Rust
- **Workspace Cargo** chia crate:
  - `core` – mô hình dữ liệu dùng chung: 44 âm IPA, bài học, từ vựng, tiến độ bé, thuật toán ôn tập ngắt quãng (dùng cho cả app lẫn server, có unit test).
  - `app` – giao diện **Dioxus** (Rust, build ra iOS + Android từ một codebase qua `dx serve --platform android/ios`); hoạt hình nhân vật bằng sprite/SVG + CSS animation, ghi âm/phát âm qua `cpal` hoặc API nền tảng.
  - `server` – **Axum + Tokio**: proxy gọi LLM (Claude API qua `reqwest`), STT, TTS, chấm phát âm; API key chỉ nằm ở server. Lưu trữ **SQLx + Postgres** (hoặc SQLite giai đoạn đầu).
  - `content` – file dữ liệu (TOML/JSON) cho từng Sound Buddy: tính cách, prompt, từ vựng, câu thoại cố định.
- **Chi phí**: cache sẵn TTS cho câu cố định; chỉ phần trò chuyện tự do mới gọi LLM realtime; giới hạn số lượt chat/ngày để kiểm soát chi phí khi còn miễn phí.

## 8. Lộ trình
- **MVP (8–10 tuần)**: 10 âm dễ đầu tiên, 3 nhân vật AI nói chuyện được, chấm phát âm, dashboard phụ huynh cơ bản.
- **V1**: đủ 44 âm, trò chơi cặp tối thiểu, cá nhân hóa ôn tập.
- **V2**: phonics (âm → chữ cái/cách viết), đọc truyện ngắn có AI kể cùng, chế độ lớp học cho giáo viên.

## 9. Mô hình kinh doanh
- **Giai đoạn đầu: miễn phí hoàn toàn**, không có màn hình thanh toán – tập trung chất lượng và tăng người dùng. Thu thập số liệu: số bé hoạt động hằng ngày, tỉ lệ quay lại, chi phí AI/người dùng.
- **Chuẩn bị sẵn cho sau này** (chưa làm): thiết kế dữ liệu có trường `plan`/`entitlements` cho tài khoản và một lớp "feature flag" ở `server`, để khi bật thanh toán không phải viết lại.
- **Khi app ổn định và đủ người dùng**: thêm freemium (miễn phí một phần âm + giới hạn chat AI/ngày; gói tháng/năm/gia đình mở toàn bộ) qua In-App Purchase của App Store / Google Play.
