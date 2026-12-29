# 0002 – Con trỏ là đốm laser

Trạng thái: đã duyệt phần ý tưởng (Kihu, 2026-12-29): "làm như một đốm laser (phải rõ) và mèo đi theo"

## Quyết định
- Thay hình con trỏ hệ thống bằng ảnh **Laser** qua `SetSystemCursor`, thay vì ẩn con trỏ rồi vẽ một đốm lên overlay. Đốm do chính Windows vẽ nên không trễ so với tay, và nếu app bị tắt đột ngột thì vẫn còn một con trỏ dùng được.
- Thay con trỏ mũi tên, bàn tay và "đang chạy nền". Giữ nguyên con trỏ gõ chữ và các con trỏ đổi kích thước, vì hình dạng của chúng mang thông tin.
- Khôi phục bằng `SPI_SETCURSORS` khi tạm dừng, thoát, panic, hết phiên đăng nhập, và mỗi lần khởi động.
- Tắt được trong menu khay, khi đó dùng lại con trỏ Windows.

Ý tưởng đốm laser là của Kihu. Cách làm và danh sách con trỏ được thay là lựa chọn của agent, đã báo Kihu, có thể đổi.
