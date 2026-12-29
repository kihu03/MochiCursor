# 0004 – Mèo bám sát con trỏ

Trạng thái: hướng đi do Kihu yêu cầu (2026-12-29): "model nhỏ đi, mèo di chuyển nhanh sát", tham khảo cảm giác di chuyển của catcursor.space. Con số do agent chọn.

## Quyết định
- Cỡ Vừa giảm từ 72 xuống 48 px mỗi đơn vị (Nhỏ 36, Lớn 64). Mèo cao khoảng 80–90 px ở màn hình 100%.
- Mèo đứng với chân ngay cạnh đốm laser, thân nằm phía trên, về phía nó vừa chạy tới. Trước đây nó đứng lệch hẳn sang một bên.
- Khoảng cách tới đốm giảm theo hàm mũ (hệ số 16 mỗi giây), không giới hạn tốc độ: 400 px mất khoảng 0,3 giây.
- Trong tầm với của chân, đốm dịch qua lại thì mèo chỉ quay đầu theo, không chạy.
- Điểm đứng chỉ phụ thuộc vị trí, không phụ thuộc hướng mặt, để tránh lỗi lật hướng liên tục của bản C#.
- Cú vồ chạy nhanh gấp 1,8 lần và trượt theo nếu chuột đi tiếp sau khi bấm.
- Sát mép trên màn hình, mèo né sang bên để không che chỗ đang bấm.

## Hệ quả
- Khi chuột đi lên, thân mèo có thể che nội dung ngay quanh đốm. Đốm vẫn luôn nằm trên mèo vì nó là con trỏ hệ thống.
- Chỉ tham khảo hành vi quan sát được. Không dùng code, hình hay chuyển động của catcursor.space.
