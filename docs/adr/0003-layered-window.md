# 0003 – Đưa hình lên màn hình bằng UpdateLayeredWindow

Trạng thái: đang dùng (agent chọn, 2026-12-29)

## Quyết định
- wgpu vẽ mèo ra ảnh trong bộ nhớ, rồi `UpdateLayeredWindow` đưa ảnh đó lên một cửa sổ nhỏ vừa đủ chứa mèo.
- Nhịp khung hình theo `DwmFlush`. Khi mèo nằm yên còn khoảng 30 fps, khi ngủ khoảng 10 fps, khi tạm dừng thì không vẽ.
- Vị trí chuột và cú bấm được đọc theo từng khung hình (`GetCursorPos`, `GetAsyncKeyState`), không cài hook chuột toàn hệ thống. Hook chạy chậm sẽ làm chuột cả máy bị ì.

## Số đo (RTX 3050, ảnh 278 × 278 px, bản release; cỡ mặc định sau này nhỏ hơn)
- Mèo chạy: 0,4–0,6% tổng CPU. Mèo ngủ: 0–0,14%.
- Khoảng 3,4 ms mỗi khung hình, gồm cả thời gian chờ GPU và chép ảnh.

## Hệ quả
- Ảnh phải chép từ GPU về RAM mỗi khung hình. Với cửa sổ nhỏ thì chi phí này chấp nhận được.
- Chưa đo so sánh với DirectComposition, vì cách hiện tại đã đạt mục tiêu dưới 2% CPU. Nếu sau này cần mèo rất lớn thì nên đo lại.
- Lớp Niri sẽ cần cách đưa hình riêng, nhưng dùng lại được ảnh mà `mochi-render` trả về.
