# Thiết kế (kỹ thuật)

Cốt truyện, nhân vật và lore là canon trong [`gdd/`](../gdd/README.md) — file này chỉ nói
về hệ thống. Không định nghĩa lại chuyện ở đây.

## Ý tưởng ở mức hệ thống

Elias trở về nông trại; mỗi chương là một phiên bản ký ức của cùng nông trại đó. Thứ thay
đổi giữa các phiên bản không phải level design mà là **một tham số duy nhất**: độ méo của
ký ức. Kinh dị đến từ việc nhận ra ký ức của chính mình đang bị sửa: cửa sổ ở sai tường,
cánh đồng ngô dài hơn hôm qua, tiếng bò rống lặp đúng 4 giây.

## Ký ức bị bóp méo

Một seed cho cả nông trại. `corruption` là biến duy nhất đổi giữa các chương, nên mọi bề
mặt vẫn "đúng là nông trại đó", chỉ là nhớ sai.

| corruption | Trạng thái | Biểu hiện |
|---|---|---|
| 0.00 | Original memory | Bình thường, ấm, gia đình còn |
| 0.25 | Unstable | Texture lệch, âm thanh bắt đầu lặp |
| 0.50 | Distorted | Cửa sai vị trí, cây chết, scanline |
| 0.75 | Corrupted | Kiến trúc biến dạng, thực thể xuất hiện |
| 1.00 | Collapse | Không gian sụp, mất cấu trúc |

Điểm kỹ thuật: **không** có 5 bộ asset. Có một hàm sinh và một tham số. `memory_age` tách
riêng khỏi `corruption`: ký ức cũ thì bạc màu (sepia), ký ức sai thì rách (glitch).

## Phân bổ procedural / thủ công

- Procedural: bề mặt, vật liệu, chi tiết mục nát, biến thể nhỏ, âm thanh nền.
- Thủ công: nhịp từng cảnh, vị trí sự kiện kinh dị, dialogue, thứ tự tiết lộ, layout
  của những phòng phải đúng. Một căn phòng đáng sợ vì nó được đặt đúng chỗ.

## Prototype hiện tại

Nhà kho 12x12m trong cánh đồng ngô, render 320x180. Bấm `R` để đi từ ký ức nguyên vẹn
sang ký ức 80% méo: cùng seed, cùng hình học, toàn bộ bề mặt đổi tính cách. Vết nứt trên
tường phía bắc là thứ duy nhất tự phát sáng. Sau ~25 giây (hoặc bấm `H`): đèn tắt, bóng
người đứng chỗ bạn đang nhìn, và corruption không bao giờ trở lại 0 nữa.

## Milestone

1. [x] Bevy first-person controller
2. [x] Low-resolution render pipeline (320x180 → nearest upscale)
3. [x] Procedural texture generator + asset lab
4. [x] Nhà kho dựng từ mesh sinh bằng code
5. [x] Ánh sáng, sương mù (âm thanh: chưa, thiếu libasound)
6. [x] Rift bằng WESL (nứt, vân bò, alpha trong suốt, glitch theo corruption)
7. [x] Hai trạng thái ký ức + chuyển đổi
8. [x] Một sự kiện kinh dị có kịch bản (đèn tắt → bóng người → ký ức hỏng vĩnh viễn)
9. [ ] Chapter 1 playable: vào nhà, tìm vật, corruption tự tăng theo tiết lộ

## Câu hỏi còn mở

- Corrupt dần trong lúc chơi (mỗi bước chân) hay theo trigger kịch bản? Trigger cho kiểm
  soát nhịp tốt hơn, nhưng corruption liên tục làm cảnh "nhớ ra" mạnh hơn.
- Có nên cho người chơi thấy seed? Không — nhưng nên lưu trạng thái ký ức để quay lại.
