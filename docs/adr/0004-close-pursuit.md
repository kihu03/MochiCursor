# 0004 – Mèo bám sát con trỏ

Trạng thái: hướng đi do Kihu yêu cầu (2026-12-29): "model nhỏ đi, mèo di chuyển nhanh sát", tham khảo cảm giác di chuyển của catcursor.space. Con số do agent chọn.

## Quyết định
- Cỡ Vừa giảm từ 72 xuống 48 px mỗi đơn vị (Nhỏ 36, Lớn 64). Mèo cao khoảng 80–90 px ở màn hình 100%.
- Đốm luôn ở phía trước mèo, ngay mép thân: chạy lên thì đốm ở trên đầu, chạy ngang thì trước mũi, chạy xuống thì trước chân (Kihu yêu cầu, 2026-12-29).
- Khoảng cách tới đốm giảm theo hàm mũ (hệ số 16 mỗi giây), không giới hạn tốc độ: 400 px mất khoảng 0,3 giây.
- Đốm nhích nhẹ thì mèo chủ yếu quay đầu theo, không chạy. Rê chậm thì mèo quay người theo quãng đường nó đã thật sự đi, nên không trôi lùi.
- Điểm đứng chỉ phụ thuộc vị trí, không phụ thuộc hướng mặt, để tránh lỗi lật hướng liên tục của bản C#.
- Cú vồ chạy nhanh gấp 1,8 lần và trượt theo nếu chuột đi tiếp sau khi bấm.
- Đốm đã ở sát mèo thì cú bấm được đáp bằng một cú khều hai nhịp bằng một chân trước (0,5 giây, thân gần như đứng yên). Bấm khi mèo còn xa thì mèo vồ. Bấm thêm lúc đang khều thì khều thêm một lượt.
- Muốn sang bên kia đốm, mèo đi vòng quanh đốm với tốc độ có giới hạn, không nhảy xuyên qua.
- Mèo luôn nằm trọn trong vùng làm việc của màn hình, tính theo tư thế thật từng khung. Bị kẹt giữa đốm và mép thì mèo trượt dọc theo mép.
- Đốm laser không có viền trắng (Kihu yêu cầu). Thân đỏ rộng khoảng 13 px ở màn hình 100%, viền ngoài đỏ sẫm mảnh.
- Đốm không chạm vào mèo khi mèo đi theo, vồ, khều, nằm và ngủ (Kihu yêu cầu, 2026-12-29; sau đó nới cho các hành động cần chạm, xem ADR 0005). Mỗi khung hình, `outline.rs` tính phần màn hình mà tư thế hiện tại che và đẩy mèo ra đủ để đốm, quầng sáng và một khe nhỏ (bán kính 14 px ở 100%) nằm ngoài. Quy tắc này vẫn đúng ở sát mép màn hình.
- Vồ đáp ngay trước đốm thay vì lên đốm.
- Kéo chuột thẳng về phía mèo thì mèo vòng ra sau đốm. Vị trí đốm được đoán trước 30 ms để bù độ trễ của overlay.

Các mục về rê chậm, khều, đi vòng và mép màn hình được thêm sau khi astra review (Kihu duyệt, 2026-12-29).

## Hệ quả
- Đốm nhỏ và không có viền trắng nên khó thấy hơn trên nền đỏ.
- Chỉ tham khảo hành vi quan sát được. Không dùng code, hình hay chuyển động của catcursor.space.
- Hệ điều hành vẽ con trỏ ngay, còn mèo trễ khoảng một khung hình. Giật chuột đột ngột về phía mèo có thể vẫn chạm trong một khung. Test với độ trễ một khung: 9 trên 5.171 khung.
- `mochi-render/tests/clear.rs` soi từng điểm ảnh để giữ quy tắc này.
- `mochi-render/tests/edges.rs` kiểm tra mèo không bị cắt ở góc và mép màn hình.
