# 0005 – Các trò của Mochi

Trạng thái: đã duyệt (Kihu, 2026-12-29): "hãy làm luôn các, nới lỏng luật đốm không chạm mèo, hợp logic là được". Danh sách lấy từ bản C#; con số do agent chọn.

## Quyết định
| Trò | Kích hoạt |
|---|---|
| Vươn vai, ngáp | Chuột nhích khi mèo đang ngủ; thỉnh thoảng trước khi nằm |
| Giật mình | Bấm khi mèo đang ngủ |
| Cuộn tròn lăn | Con lăn chuột. Lăn ra xa đốm một vòng rồi lăn về, nghỉ 1 giây giữa hai lần |
| Chóng mặt | Lắc chuột nhanh: 5 lần đổi hướng trong 1 giây |
| Kêu meo, tim | Chuột phải |
| Gừ gừ, tim | Chuột giữa, hoặc rê chậm trên đầu mèo |
| Nhún nhảy, nốt nhạc | Phím âm lượng |
| Đu theo con trỏ | Giữ chuột trái 0,3 giây, hoặc kéo quá 28 px. Thả ra thì mèo rơi xuống |

- Đốm chỉ được chạm mèo khi mèo đang được vuốt, đang đu, đang chóng mặt, hoặc phải lăn ngang qua đốm. Xong việc thì mèo tự lùi ra một cách mượt mà, rồi luật cũ có hiệu lực lại. `Cat::touched()` cho biết lúc nào được phép.
- Trò nhẹ (vươn vai, meo, gừ gừ, nhún nhảy) nhường chỗ cho mọi việc khác. Trò còn lại chạy cho xong.
- Mọi trò nằm trong `mochi-core/src/trick.rs`; tim, sao, nốt nhạc, chữ Z nằm trong `rig.rs` và do shader vẽ. Nền tảng khác chỉ cần gọi `click`, `hold`, `wheel`, `meow`, `purr`, `dance` và phát `sounds()`.
- Âm thanh được tổng hợp bằng code, không có file. Chỉ meo, gừ gừ, chóng mặt và lúc bám vào con trỏ mới có tiếng; bấm và cuộn chuột thì im. Tiếng meo cách nhau ít nhất 3 giây. Tắt được trong menu.
- Trên Windows, con lăn đọc bằng Raw Input thay vì hook như bản C#, để không làm chậm chuột của chương trình khác.

## Hệ quả
- Kéo để bôi đen chữ hay kéo cửa sổ cũng làm mèo đu theo.
- Âm thanh phát lần lượt: tiếng mới cắt tiếng cũ.
