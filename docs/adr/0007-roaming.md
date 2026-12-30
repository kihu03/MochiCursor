# 0007 – Đi lại tự do và hai cỡ nhỏ hơn

Trạng thái: do Kihu yêu cầu (2026-12-30): "nhỏ hơn nữa", "đi lại tự do trên màn hình", "tương tác khác với hành động của mình như là kéo thả được". Chi tiết và con số do agent chọn. Số 0006 dành cho Corgi.

## Quyết định
- Thêm hai cỡ: Tí hon (18 px mỗi đơn vị) và Rất nhỏ (26). Cỡ mặc định vẫn là Vừa (48).
- "Đi lại tự do" là một lựa chọn trong menu, mặc định tắt. Tắt thì mèo đi theo đốm như cũ.
- Khi bật, mèo đi theo một đốm vô hình của riêng nó. Nhờ vậy đi, nằm, ngủ và mép màn hình dùng chung code với chế độ đi theo.
- Mèo đi một đoạn rồi nghỉ, có lúc nằm hoặc ngủ. Nó tránh con trỏ, nhưng thỉnh thoảng tới ngồi cạnh khi chuột đứng yên.

| Hành động trên mèo | Mèo làm gì |
|---|---|
| Bấm trái rồi kéo | Bị nhấc gáy đi theo, thả đâu ở đó |
| Vừa nhấc vừa lắc | Thả xuống thì chóng mặt |
| Bấm trái rồi thả | Kêu meo; đang ngủ thì giật mình |
| Chuột phải, chuột giữa, con lăn, vuốt chậm | Kêu meo, gừ gừ, lộn nhào, gừ gừ |

- Bấm ở gần mèo thì nó có thể vồ tới, nhiều nhất 12 giây một lần. Phím âm lượng vẫn làm nó nhún nhảy.
- Cửa sổ overlay chỉ nhận chuột khi con trỏ nằm trên thân mèo, hoặc khi đang nhấc nó. Lúc khác mọi cú bấm đi xuyên qua như trước. Kéo từ chỗ khác ngang qua mèo cũng đi xuyên qua.

## Hệ quả
- Khi bật, bấm trúng mèo thì chương trình phía sau không nhận cú bấm đó. Cần thì kéo mèo ra chỗ khác.
- Nền tảng khác gọi thêm `Cat::roam`, dùng `Cat::catches()` để biết lúc nào nhận chuột và `Cat::place_on_screen()` để biết mèo ở màn hình nào.
- Mèo chỉ tự đi trong màn hình nó đang đứng. Muốn sang màn hình khác thì kéo nó sang.
