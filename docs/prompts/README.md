# Prompt giao việc cho Gemini Pro

| File | Dùng khi nào |
|---|---|
| [00-boi-canh-chung.md](00-boi-canh-chung.md) | Dán **đầu tiên** mỗi cuộc trò chuyện (hoặc đặt làm Gem). Chứa mô tả dự án, hiện trạng code, quy ước, định dạng câu trả lời |
| [sprint-1.md](sprint-1.md) | 8 prompt sẵn dùng cho Sprint 1: T0.3, T0.4, T0.5, T1.1, T1.2, T1.3, T3.0 ⚠️, T4.1 ⚠️ |
| [mau-giao-viec.md](mau-giao-viec.md) | Mẫu cho các việc sau, ví dụ điền sẵn T2.2, checklist duyệt code |

Quy trình mỗi việc: bối cảnh chung → prompt việc + đính kèm file mới nhất → nhận code → chạy checklist → commit → cập nhật ✅ trong [phân chia công việc](../phan-chia-cong-viec.md).

Mẹo: mỗi việc một cuộc trò chuyện mới để Gemini không nhầm code cũ; nếu kết quả sai, trả lại nguyên văn lỗi của `cargo` thay vì mô tả.
