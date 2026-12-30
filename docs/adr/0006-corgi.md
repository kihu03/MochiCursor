# 0006 – Chọn mèo Mochi hoặc chó Corgi

Trạng thái đang dùng trên nhánh `corgi`, chờ Kihu duyệt ngoại hình.

## Quyết định

- Chọn một con trong mục **Thú cưng** ở khay hệ thống. Tệp cũ thiếu trường `pet` sẽ dùng mèo và giữ các giá trị còn lại. Khi chọn Corgi, menu ẩn mục **Màu lông** và vẫn nhớ màu của mèo.
- Hai con dùng chung chuyển động và các trò. `Pose.pet` quyết định tỉ lệ cơ thể, hình chiếu để tránh đốm và tiếng kêu. Đổi con khi đang chạy vẫn giữ vị trí và nhịp chuyển động.
- Corgi có thân dài, chân ngắn, tai dựng, mõm nhô, lưỡi hồng và đuôi cộc nhỏ, trắng hoàn toàn. Mông có mảng trắng hình trái tim trên nền lông đỏ; đuôi nằm ngay trên khe lõm của trái tim, và đùi sau màu đỏ để viền trái tim không bị mất. Lưới 3D và các mảng lông đỏ trắng được tạo bằng mã. Khi được vuốt, chó thở hổn hển. Khi bấm chuột phải hoặc đánh thức chó bằng cú bấm, chó sủa. Hai âm thanh đều được tổng hợp trong `mochi-core`.

## Hệ quả

Để chừa chỗ cho mõm mà vẫn theo kịp đốm, Corgi dùng tầm ngang 1,27 đơn vị và hệ số đuổi 17,5 mỗi giây. Khi sát mép màn hình không đủ chỗ đu, chó tránh đốm cho đến khi có thể bám bằng gáy. Các phép thử điểm ảnh dùng cùng giới hạn cho cả hai con.
