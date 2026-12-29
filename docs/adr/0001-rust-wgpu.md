# 0001 – Viết lại bằng Rust + wgpu, thay C# WinForms

Trạng thái: đã duyệt (Kihu, 2026-12-29)

## Bối cảnh
Bản C# vẽ mèo 2D bằng GDI+, chỉ có hai hướng trái/phải và gắn chặt với Windows. Hình mới là mèo 3D (nhánh `prototype/mochi-3d`). App sẽ chạy trên Windows trước; phần Niri (Wayland) do agent trên máy Niri làm sau.

## Quyết định
- Lõi hành vi và khung xương là Rust thuần, không gọi API hệ điều hành.
- Vẽ bằng wgpu, dùng chung cho mọi nền tảng.
- Mỗi nền tảng có một lớp riêng cho cửa sổ, input, con trỏ và khay hệ thống.
- Bản C# nằm ở `main` cho đến khi bản mới được duyệt.

## Hệ quả
- Phải viết lại overlay, tray, hotkey và cài đặt trên Windows.
- Agent Niri chủ yếu thêm một lớp nền tảng mới, không phải sửa lõi hay renderer.
- Máy Windows này không có MSVC: build bằng toolchain `stable-x86_64-pc-windows-gnu`, cần `dlltool` của msys2 ucrt64 trong PATH lúc build.
