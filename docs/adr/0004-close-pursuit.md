# 0004 – Mèo bám sát con trỏ

Trạng thái: hướng đi do Kihu yêu cầu (2026-12-29): "model nhỏ đi, mèo di chuyển nhanh sát", tham khảo cảm giác di chuyển của catcursor.space. Con số do agent chọn.

## Quyết định
- Cỡ Vừa giảm từ 72 xuống 48 px mỗi đơn vị (Nhỏ 36, Lớn 64). Mèo cao khoảng 80–90 px ở màn hình 100%.
- Đốm luôn ở phía trước mèo, ngay mép thân: chạy lên thì đốm ở trên đầu, chạy ngang thì trước mũi, chạy xuống thì trước chân (Kihu yêu cầu, 2026-12-29).
- Khoảng cách tới đốm giảm theo hàm mũ (hệ số 16 mỗi giây), không giới hạn tốc độ: 400 px mất khoảng 0,3 giây.
- Đốm nhích nhẹ thì mèo chủ yếu quay đầu theo, không chạy.
- Điểm đứng chỉ phụ thuộc vị trí, không phụ thuộc hướng mặt, để tránh lỗi lật hướng liên tục của bản C#.
- Cú vồ chạy nhanh gấp 1,8 lần và trượt theo nếu chuột đi tiếp sau khi bấm.
- Sát mép trên màn hình, mèo đứng dưới đốm. Bị mép màn hình chặn thì mèo né sang bên.
- Đốm laser không có viền trắng (Kihu yêu cầu). Thân đỏ rộng khoảng 13 px ở màn hình 100%, viền ngoài đỏ sẫm mảnh.

## Hệ quả
- Đốm nhỏ và không có viền trắng nên khó thấy hơn trên nền đỏ.
- Chỉ tham khảo hành vi quan sát được. Không dùng code, hình hay chuyển động của catcursor.space.
