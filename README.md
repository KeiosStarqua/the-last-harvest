# The Last Harvest

Game kinh dị first-person, pixel art sinh hoàn toàn từ code. Bevy 0.20 + Rust. Không có
file ảnh nào trong repo: mỗi bề mặt là kết quả của một `u64` seed cộng với trạng thái ký
ức hiện tại.

## Chạy

```bash
cargo run -p the_last_harvest      # prototype: nhà kho + cánh đồng ngô, render 320x180
cargo run -p asset_lab -- 42 32    # đổ texture ra target/asset_lab/*.png
cargo test --workspace             # deterministic, tiling, alpha, corruption
```

Điều khiển: `WASD` đi, chuột nhìn, `Shift` chạy, `R` bóp méo ký ức, `H` gọi thứ trong
nhà kho, `Esc` thoát.

| Biến môi trường | Tác dụng |
|---|---|
| `HARVEST_SEED` | seed của nông trại (mặc định 42) |
| `HARVEST_CORRUPTION` | độ méo ký ức lúc bắt đầu (0..1) |
| `HARVEST_YAW` | góc nhìn ban đầu, radian (dùng để chụp ảnh) |
| `HARVEST_HORROR` | số giây trước khi sự kiện kinh dị xảy ra (mặc định 25) |
| `HARVEST_SHOT` / `HARVEST_SHOT_WINDOW` | render vài frame, ghi PNG rồi thoát |
| `HARVEST_SHOT_PHASE=1` | chờ đúng lúc bóng người xuất hiện mới chụp |
| `HARVEST_SHOW_HARVESTER=1` | đặt sẵn bóng người trong phòng để soi art |

## Cấu trúc

```
crates/procedural   harvest-engine: noise, palette, texture, sprite, corruption (không dependency)
crates/game         Bevy app: render hạ phân giải, nhà kho, cánh đồng ngô, rift shader, horror director
crates/game/assets  shaders/rift.wesl (WESL, biên dịch lúc chạy)
tools/asset_lab     render texture ra PNG để soi bằng mắt
docs/  gdd/         kiến trúc / canon cốt truyện
```

## Harvest Engine

`AssetGenerator::generate(seed, &GenerationContext)` trả về pixel thuần. Cùng seed và
cùng corruption luôn ra đúng một ảnh, trên mọi máy. Không có asset ngoài, không có
network, không có bước build asset. Muốn đổi phong cách: sửa ramp trong `palette.rs`.

Chi tiết: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · Thiết kế: [docs/GAME_DESIGN.md](docs/GAME_DESIGN.md) · Cốt truyện: [gdd/](gdd/README.md)

## Bản phát hành

Binary cần thư mục `assets/` nằm cạnh nó (chỉ chứa shader). Chạy từ thư mục đó, hoặc đặt
`BEVY_ASSET_ROOT` trỏ tới thư mục chứa `assets/`.
