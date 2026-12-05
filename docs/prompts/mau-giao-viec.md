# Mẫu prompt giao việc (cho các việc từ Sprint 2 trở đi)

Sao chép mẫu, điền theo dòng của việc trong [phân chia công việc](../phan-chia-cong-viec.md). Luôn dán [bối cảnh chung](00-boi-canh-chung.md) trước.

```text
Việc <ID>: <tên việc>.

Đính kèm: <các file Gemini cần đọc/sửa – luôn là bản mới nhất trên nhánh>.

Bối cảnh: <1–3 câu: việc này phục vụ màn hình/luồng nào, đã có gì từ việc trước (<ID phụ thuộc>)>.

Yêu cầu:
- <file/module cần tạo hoặc sửa>
- <kiểu dữ liệu, hàm, route – tên cụ thể, chữ ký nếu đã biết>
- <quy tắc nghiệp vụ, giới hạn (ví dụ ≤ 15 từ, 0–100 điểm, 429 khi vượt giới hạn)>
- <bảo mật / quyền riêng tư trẻ em liên quan>
- Test: <các trường hợp phải có, gồm trường hợp biên và lỗi>

Không làm: <phần thuộc việc khác, để tránh Gemini làm lan ra>.

Xong khi: <tiêu chí "Xong khi" trong bảng phân chia công việc>.
```

## Ví dụ điền sẵn – T2.2 Đăng nhập phụ huynh

```text
Việc T2.2: Phụ huynh đăng ký/đăng nhập (argon2 + JWT).

Đính kèm: server/src/ (toàn bộ), server/Cargo.toml, migrations/ (từ T2.1), docs/thiet-ke-ui-ux-va-kien-truc.md mục 2.3–2.4.

Bối cảnh: Chỉ phụ huynh có tài khoản; bé dùng hồ sơ con dưới tài khoản phụ huynh (T2.3). Bảng `parents` đã có từ T2.1.

Yêu cầu:
- Module server/src/auth/: `POST /auth/register {email, password}` → 201; `POST /auth/login` → `{access_token, expires_in}`.
- Băm mật khẩu bằng argon2 (tham số mặc định của crate), mật khẩu tối thiểu 8 ký tự; email chuẩn hoá chữ thường.
- JWT HS256, hạn 7 ngày, secret đọc từ JWT_SECRET (thêm vào Config và .env.example); extractor Axum `AuthParent { parent_id }` dùng cho route cần đăng nhập.
- Thông báo lỗi không tiết lộ email có tồn tại hay không.
- Rate limit đơn giản cho /auth/login: 5 lần/phút/IP (trong bộ nhớ là đủ ở MVP).
- Test: đăng ký trùng email → 409; sai mật khẩu → 401; token hết hạn → 401; token hợp lệ đi qua extractor.

Không làm: CRUD hồ sơ bé (T2.3), quên mật khẩu, đăng nhập Google/Apple.

Xong khi: Sai mật khẩu → 401; token hết hạn → 401; cargo test qua.
```

## Checklist duyệt code Gemini trả về
- [ ] Chạy `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
- [ ] Không đổi API công khai cũ ngoài yêu cầu; test cũ vẫn còn.
- [ ] Phụ thuộc mới có lý do, phiên bản tồn tại thật (kiểm trên crates.io).
- [ ] Không có key/mật khẩu trong code; không log lời nói của trẻ.
- [ ] Đọc mục "Giả định & câu hỏi mở" – kiểm tra những chỗ Gemini không chắc.
- [ ] Commit theo từng việc, message dạng `T1.2: add spaced repetition scheduler`.
