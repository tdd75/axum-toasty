# Phạm vi axum-toasty

## Các luồng giữ lại

| Phần | Có sẵn | Điểm bắt đầu |
| --- | --- | --- |
| HTTP | Rust 2024, Tokio, Axum, Tower, Swagger UI, OpenAPI, mã lỗi và thông báo Việt/Anh | [Router](src/core/api/route.rs), [middleware](src/core/layer), [i18n](src/core/translation/locales) |
| Dữ liệu | Toasty, PostgreSQL, UUID, transaction theo request, phân trang và sắp xếp, SQLite khi test | [Kết nối và model](src/core/db/connection.rs), [migration](toasty/migrations) |
| Xác thực | Mật khẩu Argon2, JWT và cookie HttpOnly, xoay refresh token, xác nhận email, OTP đặt lại mật khẩu, Google OAuth, WebAuthn, Turnstile | [Use case auth](src/use_case/auth), [dịch vụ](src/service/auth) |
| Phiên và tài khoản | Profile, avatar, thiết bị đang đăng nhập, thu hồi một hoặc nhiều phiên, xóa tài khoản | [Session](src/use_case/session), [user](src/use_case/user) |
| Admin | Quản lý người dùng, vai trò admin/user, trạng thái, xác minh, hạn mức, thống kê, cấu hình và phản hồi | [Use cases](src/use_case), [API](src/api) |
| Tác vụ nền | Redis, worker trong tiến trình API, cron, hàng đợi, cache trạng thái, hủy tác vụ, tiến độ WebSocket, dọn token và upload | [Worker](src/core/async), [task](src/task), [broadcast](src/core/broadcast) |
| Vận hành | Health check, log và trace, OpenTelemetry, Grafana, runbook CLI/API, backup và restore PostgreSQL, Docker, nginx, certbot và rollout | [Runbook](src/core/runbook/registry.rs), [telemetry](src/config/telemetry.rs), [Makefile](Makefile) |
| Kiểm thử | Clippy, rustfmt, cargo test, llvm-cov, k6, pre-commit, GitHub Actions | [Tests](tests), [benchmark](benchmark) |

## Tích hợp tùy chọn

- Local dùng PostgreSQL, Redis và Mailpit. Cấu hình SMTP hoặc Resend để gửi mã thật. Thay JWT_SECRET và ADMIN_EMAIL trước khi chạy.
- Google cần OAuth client và callback tương ứng. Drive cần thêm Drive API. Passkey dùng origin APP_URL của web. Turnstile cần khóa ở cả hai ứng dụng.
- S3 qua OpenDAL dùng cho avatar, upload trực tiếp, chia sẻ tệp, thumbnail, chuyển thư mục với Drive và xuất ZIP. Cấu hình bucket backup riêng nếu cần. Có thể chạy phần tài khoản mà không cần S3.
- OTLP chỉ xuất dữ liệu khi đặt endpoint. Cấu hình nằm trong [.env.example](.env.example) và [.env.prod.example](.env.prod.example).
- WebSocket /ws/v1/session/ báo đăng xuất tức thời trong cùng tiến trình. Khi có nhiều replica, cần chuyển sự kiện này qua broker nếu muốn thông báo ngay trên mọi replica. API kiểm tra phiên trong cơ sở dữ liệu.

## Ranh giới nghiệp vụ

Giữ quản lý file, Drive và phản hồi làm ví dụ có thể thay thế. Đã bỏ player, playlist, lượt thích, bìa nhạc, lịch sử đọc, ghi chú, kệ sách và trợ lý AI. Migration đầu tiên tạo 12 bảng với UUID cho dự án mới. Không dùng migration này để nâng cấp cơ sở dữ liệu cũ.

Khi thêm tính năng, đi từ [model](src/model) qua repository, service dùng chung nếu cần, use_case theo module, DTO, handler, route và OpenAPI. Đăng ký model tại connection.rs rồi chạy make db-generate, kiểm tra SQL và chạy make db-migrate. Viết test ngoài src và cập nhật client web.

- [Feedback](src/use_case/feedback) là ví dụ CRUD có phân quyền.
- [Xuất ZIP](src/use_case/file/export_file_use_case.rs) và [file_task](src/task/file_task.rs) là ví dụ trả HTTP 202, nhận task_id và theo dõi qua /ws/v1/task/{task_id}/.
