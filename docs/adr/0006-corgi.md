# 0006 – Chọn mèo Mochi hoặc chó Corgi

Trạng thái đang dùng trên nhánh `corgi`, chờ Kihu duyệt ngoại hình.

## Quyết định

- Chọn một con trong mục **Thú cưng** ở khay hệ thống. Tệp cũ thiếu trường `pet` sẽ dùng mèo và giữ các giá trị còn lại. Khi chọn Corgi, menu ẩn mục **Màu lông** và vẫn nhớ màu của mèo.
- Hai con dùng chung chuyển động và các trò. `Pose.pet` quyết định tỉ lệ cơ thể, hình chiếu để tránh đốm và tiếng kêu. Đổi con khi đang chạy vẫn giữ vị trí và nhịp chuyển động.
- Corgi có thân dài, chân ngắn, tai dựng, mõm nhô và lưỡi hồng. Đuôi cộc nhỏ, trắng hoàn toàn, gốc rộng ôm theo lưng. Chùm lông đuôi phồng mềm, thuôn dần và hơi cong lên ở chóp. Ngay dưới đuôi, mảng lông trắng hình trái tim ôm theo hai má mông tròn và thuôn dần xuống giữa hai đùi sau màu đỏ. Lưới 3D và các mảng lông đỏ trắng được tạo bằng mã. Khi được vuốt, chó thở hổn hển. Khi bấm chuột phải hoặc đánh thức chó bằng cú bấm, chó sủa. Hai âm thanh đều được tổng hợp trong `mochi-core`.

## Hệ quả

Để chừa chỗ cho mõm mà vẫn theo kịp đốm, Corgi dùng tầm ngang 1,27 đơn vị và hệ số đuổi 17,5 mỗi giây. Khi sát mép màn hình không đủ chỗ đu, chó tránh đốm cho đến khi có thể bám bằng gáy. Các phép thử điểm ảnh dùng cùng giới hạn cho cả hai con.
