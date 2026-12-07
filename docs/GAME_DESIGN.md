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

| corruption | Trạng thái | Biểu hiện | Chương |
|---|---|---|---|
| 0.05 | Happy | bình thường, ấm, đồ đạc đúng chỗ | 2 |
| 0.35 | Distorted | texture lệch, cháy sáng, đồ đạc xê dịch | 1, 3 |
| 0.72 | Corrupted | tối, xanh lạnh, ảnh mất mặt, cây chết | 4, 5, 7 |
| 0.95 | Forgotten | gần như đen, chỉ còn thứ không thể quên | 6 |

Điểm kỹ thuật: **không** có bốn bộ asset. Có một hàm sinh và một tham số. `memory_age`
tách riêng khỏi `corruption`: ký ức cũ thì bạc màu (sepia), ký ức sai thì rách (glitch).
Ánh xạ chương → ký ức nằm trong `Chapter::memory()`, không phải một biến môi trường.

## Cấu trúc một chương

Mỗi chương là một chuỗi bước có thứ tự hiển thị nhưng không bắt buộc thứ tự làm. Một bước
là một `Flag` (một bit trong `u64`); làm xong việc tương ứng thì bit bật. Vết nứt cuối
chương chỉ mở khi **mọi** bit của chương đã bật. Đó là toàn bộ "quest system": không có
script, không có trigger volume, không có timer tiến trình.

| # | Chương | Bước | Dạy/đổi thứ gì |
|---|---|---|---|
| 1 | HOMECOMING | 3 | đọc, lật ảnh, tiếng gõ; scare kịch bản |
| 2 | THE GOOD YEARS | 3 | nhặt đồ trong ký ức đúng |
| 3 | THE EMPTY FIELD | 3 | ra ruộng; Harvester bắt đầu đi |
| 4 | THE ANIMAL ROOM | 5 | băng là nguồn truyện; cửa khoá + chìa |
| 5 | MOTHER'S VOICE | 3 | verb trên đồ đạc (bếp, nắp hầm), teleport xuống hầm |
| 6 | THE HARVEST | 3 | phòng kín, Harvester chờ sẵn, vật phẩm ẩn |
| 7 | THE LAST HARVEST | 0 | không có đường ra: ba bàn thờ là lựa chọn |

Tổng 20 bước có cổng, 21 bit cờ (bit thứ 21 là `Secret`, không phải bước). Cùng một hình
học nông trại cho cả bảy chương; khác nhau ở ký ức, vật thể được spawn sẵn và lật
`Visibility`, cửa bị khoá, và vị trí vết nứt.

## Vật phẩm

Một `u32` bitmask, 16 món: Letter, Kite, Pie, Drawing, 3 Corn Doll, 3 Tape, Stall Key,
Locket, 3 Root, DRAWING IV. Vật phẩm không có túi đồ dạng lưới, không có ô chọn: nhặt là
dùng, và mỗi món in một dòng thoại. Chức năng của chúng là ba thứ:

1. **Cổng tiến trình** — mỗi món là một `Flag`; chương chỉ xong khi đủ món.
2. **Truyện** — băng và thư mang lời thoại mà không cần cutscene.
3. **Kết thúc ẩn** — DRAWING IV (chương 6) mở bàn thờ thứ ba. Nó không bắt buộc để phá
   đảo, nên đây là phần thưởng cho người chơi kỹ.

## Kết thúc

Ba lựa chọn, không có đúng/sai rõ ràng:

| Kết thúc | Chủ đề | Điều kiện |
|---|---|---|
| LET IT REST | phá vết nứt, để nông trại yên | — |
| THE NEW FARMER | ở lại, tiếp quản | — |
| THE FIRST MEMORY | bức vẽ thứ tư, thứ có trước Arthur | DRAWING IV |

Mỗi kết thúc là một chuỗi dòng chữ ngắn, không phải màn chơi. Sau khi hết, run bị xoá
nhưng số kết thúc đã thấy được giữ trong save và hiện ở title (`ENDINGS FOUND n/3`) — mục
tiêu chơi lại là thấy đủ ba, chứ không phải giữ tiến trình.

## Nhịp và độ khó

- Không có màn hình chết. Harvester chạm người chơi thì đưa về đầu chương, giữ nguyên túi
  đồ và cờ. Scare là hậu quả về không gian, không phải mất tiến trình.
- Harvester chỉ đi khi bị nhìn ra chỗ khác, tốc độ là đi bộ (~0.6–1.5 m/s), và dừng cách
  2.5 m. Người chơi luôn chạy nhanh hơn nó (2.4 m/s, Shift 5.0), nên nó là áp lực chứ
  không phải cuộc đua.
- Chương 5 và 7 cố tình không có Harvester: một chương để nghe, một chương để chọn.
- Mục tiêu hiện trên HUD bằng chữ, nên không cần bản đồ hay marker 3D.

## Phân bổ procedural / thủ công

- Procedural: bề mặt, vật liệu, chi tiết mục nát, biến thể nhỏ, âm thanh nền, HUD font.
- Thủ công: nhịp từng cảnh, vị trí sự kiện kinh dị, thoại, thứ tự tiết lộ, layout của
  những phòng phải đúng. Một căn phòng đáng sợ vì nó được đặt đúng chỗ.
- Sinh tự động nhưng có kiểm soát: cỏ giẫm quanh cửa kho và số ngô còn lại là hàm của
  chương, không phải random mỗi lần chơi.

## Game hiện tại (0.3.0)

Nhà kho 12x12 m và nhà hai phòng trong cánh đồng ngô, render 320x180. Bảy chương chơi
liền mạch từ title screen, có save/continue, HUD chữ, âm thanh Web Audio ở bản browser.
Chương 1–3 còn scare kịch bản (~25 giây hoặc `H`); từ chương 4 trở đi scare là Harvester
đang rình, và từ chương 4 người chơi mang đèn lồng vì trời đã tối.

Giới hạn đã biết, nói thẳng:

- Một hình học nông trại cho cả bảy chương. Chương khác nhau ở ký ức và vật thể, không có
  bảy bản đồ riêng.
- Bản native im lặng; chỉ browser có tiếng.
- Không có physics engine, không có navmesh; Harvester đi thẳng và trượt theo AABB.
- Không hỗ trợ tay cầm.

## Milestone

1. [x] Bevy first-person controller
2. [x] Low-resolution render pipeline (320x180 → nearest upscale)
3. [x] Procedural texture generator + asset lab
4. [x] Nhà kho dựng từ mesh sinh bằng code
5. [x] Ánh sáng, sương mù
6. [x] Rift bằng WESL (nứt, vân bò, alpha trong suốt, glitch theo corruption)
7. [x] Bốn trạng thái ký ức, ánh xạ theo chương
8. [x] Một sự kiện kinh dị có kịch bản (đèn tắt → bóng người → ký ức hỏng)
9. [x] Bảy chương có mục tiêu, cổng và vật phẩm
10. [x] Title screen, Continue, ba kết thúc, save/autosave
11. [x] HUD font bitmap 3x5 + prompt tương tác
12. [x] Âm thanh tổng hợp trong browser
13. [ ] Bản đồ riêng cho từng chương (nếu muốn thoát khỏi "một nông trại")

## Câu hỏi còn mở

- Corrupt dần trong lúc chơi (mỗi bước chân) hay theo chương? Hiện tại theo chương, vì
  kiểm soát nhịp tốt hơn và giữ đúng "một tham số".
- Có nên cho người chơi thấy seed? Không — nhưng save đã giữ seed, nên một run có thể
  quay lại đúng nông trại đó.
- Kết thúc ẩn có nên yêu cầu thêm điều kiện (đọc đủ ba cuộn băng) hay chỉ DRAWING IV?
  Hiện chỉ DRAWING IV, để người chơi tò mò vẫn tìm được.
