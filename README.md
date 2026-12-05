# Sound Island – Đảo Âm Thanh

App điện thoại dạy trẻ em phát âm tiếng Anh theo **bảng 44 âm IPA**. Mỗi âm có một nhân vật AI ("Sound Buddy") nói chuyện với bé, chấm phát âm và góp ý khẩu hình. Viết hoàn toàn bằng **Rust**. Giai đoạn đầu **miễn phí**; tính năng thanh toán sẽ làm sau khi app ổn định và có nhiều người dùng.

📄 Ý tưởng chi tiết: [docs/y-tuong-san-pham.md](docs/y-tuong-san-pham.md)

🎨 Thiết kế UI/UX & kiến trúc: [docs/thiet-ke-ui-ux-va-kien-truc.md](docs/thiet-ke-ui-ux-va-kien-truc.md)

📋 Phân chia công việc: [docs/phan-chia-cong-viec.md](docs/phan-chia-cong-viec.md)

🤖 Prompt giao việc cho Gemini Pro: [docs/prompts/](docs/prompts/README.md)

## Cấu trúc

| Thư mục | Crate | Vai trò |
|---|---|---|
| `core/` | `sound-core` | Dữ liệu dùng chung: 44 âm IPA, khu đảo, thứ tự học, Sound Buddy |
| `server/` | `sound-server` | API Axum (sau này làm proxy LLM/STT/TTS) |
| `app/` *(sắp có)* | – | Giao diện điện thoại bằng Dioxus (iOS + Android) |

## Chạy thử

```bash
cargo test --workspace
cargo run -p sound-server
```

API: `GET /health`, `GET /phonemes` (44 âm theo thứ tự học), `GET /islands`, `GET /buddies/{ký hiệu}`.

## Chạy Postgres khi dev

```bash
cp .env.example .env
docker compose up -d db
set -a && source .env && set +a
psql "$DATABASE_URL" -c 'select 1'
docker compose down
```

*(Dùng `docker compose down -v` nếu muốn xóa sạch dữ liệu volume; nếu máy chưa cài `psql`, chạy `docker compose exec db psql -U sound -d sound_island -c 'select 1'`.)*
