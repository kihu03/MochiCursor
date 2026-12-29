# 0005 – Các trò của Mochi

Trạng thái: đã duyệt (Kihu, 2026-12-29): "hãy làm luôn các, nới lỏng luật đốm không chạm mèo, hợp logic là được". Danh sách lấy từ bản C#; con số do agent chọn.

## Quyết định
| Trò | Kích hoạt |
|---|---|
| Vươn vai, ngáp | Chuột nhích khi mèo đang ngủ; thỉnh thoảng trước khi nằm |
| Giật mình | Bấm khi mèo đang ngủ |
| Giật một tai | Lăn con lăn từng nấc. Cách nhau ít nhất 1,2 giây |
| Cuộn tròn lăn | Cuộn nhanh, khoảng 5 nấc trong 0,15 giây hoặc 6 nấc trong 0,3 giây. Lộn hai vòng về phía trước, tại chỗ, theo hướng mèo đang nhìn, nghỉ 3 giây giữa hai lần. Đốm đi quá một thân mèo hoặc chắn đường thì mèo thôi lăn và đi theo |
| Chóng mặt | Lắc chuột nhanh: 5 lần đổi hướng trong 1 giây |
| Kêu meo, tim | Chuột phải |
| Gừ gừ, tim | Chuột giữa, hoặc rê chậm về phía trán mèo khoảng 15 px trong 0,15 giây. Lướt nhanh qua thì không tính |
| Nhún nhảy, nốt nhạc | Phím âm lượng |
| Đu theo con trỏ | Bấm chuột trái cạnh mèo, giữ yên 0,3 giây rồi kéo. Kéo ngay hoặc bấm ở xa thì mèo chỉ đi theo. Thả ra thì mèo rơi xuống. Kéo ngắt được cú khều. Đốm nhấc mèo bằng gáy, ở ngay trên đỉnh đầu, bốn chân thả mềm. Hai cách cũ bị Kihu bỏ: với tay qua đầu trông gượng, ôm trước ngực thì che đốm. Sát mép màn hình không đủ chỗ thì mèo đứng cạnh đốm |

- Đốm chỉ được chạm mèo khi mèo đang được vuốt, đang đu, hoặc đang chóng mặt. Xong việc thì mèo tự lùi ra một cách mượt mà, rồi luật cũ có hiệu lực lại. `Cat::touched()` cho biết lúc nào được phép.
- Trò nhẹ (vươn vai, meo, gừ gừ, nhún nhảy) nhường chỗ cho mọi việc khác. Trò còn lại chạy cho xong.
- Mọi trò nằm trong `mochi-core/src/trick.rs`; tim, sao, nốt nhạc, chữ Z nằm trong `rig.rs` và do shader vẽ. Nền tảng khác chỉ cần gọi `click`, `hold`, `wheel`, `meow`, `purr`, `dance` và phát `sounds()`.
- Âm thanh được tổng hợp bằng code, không có file. Chỉ meo, gừ gừ, chóng mặt và lúc bám vào con trỏ mới có tiếng; bấm và cuộn chuột thì im. Tiếng meo cách nhau ít nhất 3 giây. Tắt được trong menu.
- Trên Windows, con lăn đọc bằng Raw Input thay vì hook như bản C#, để không làm chậm chuột của chương trình khác.

## Sửa sau lần review thứ hai (2026-12-29)
- Mỗi lỗi được dựng lại trong `mochi-core/tests/natural.rs` và `mochi-render/tests/edges.rs` trước khi sửa.
- Rời khỏi đốm hay đi theo lại sau một trò thì lấy đà dần, không bật đi.
- Chạy nhanh thì sải dài và chuyển sang phi.
- Hai màn hình kề nhau: mèo được đứng vắt qua đường nối, trừ khi có thanh tác vụ hoặc khoảng trống ở giữa.

## Hệ quả
- Kéo để bôi đen chữ, kéo cửa sổ và cuộn trang để đọc không làm mèo đu hay lăn (Kihu chọn, 2026-12-29).
- Âm thanh phát lần lượt: tiếng mới cắt tiếng cũ.
