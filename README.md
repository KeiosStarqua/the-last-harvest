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
nhà kho, `Esc` thoát. Trên điện thoại: ngón cái trái là cần điều khiển (kéo lên để
tiến), ngón cái phải để ngoảnh đầu; máy phải nằm ngang.

| Biến môi trường | Tác dụng |
|---|---|
| `HARVEST_SEED` | seed của nông trại (mặc định 42) |
| `HARVEST_CORRUPTION` | độ méo ký ức lúc bắt đầu (0..1) |
| `HARVEST_YAW` | góc nhìn ban đầu, radian (dùng để chụp ảnh) |
| `HARVEST_HORROR` | số giây trước khi sự kiện kinh dị xảy ra (mặc định 25) |
| `HARVEST_SHOT` / `HARVEST_SHOT_WINDOW` | render vài frame, ghi PNG rồi thoát |
| `HARVEST_SHOT_PHASE=1` | chờ đúng lúc bóng người xuất hiện mới chụp |
| `HARVEST_SHOW_HARVESTER=1` | đặt sẵn bóng người trong phòng để soi art |

## Web (WASM)

```bash
cd web
npm install
npm run dev        # vite dev server, debug wasm
npm run deploy     # build tại máy rồi wrangler deploy (dự phòng khi CI hỏng)
```

Live: https://the-last-harvest.khoi0941.workers.dev

### Deploy pipeline

Cloudflare không có Rust trong image build, nên WASM **không** được biên dịch ở đó.
GitHub Actions build rồi phát hành artifact, Cloudflare chỉ tải về và deploy:

```
push main
  └─ GitHub Actions: cargo → wasm-bindgen → vite build
       ├─ chặn nếu wasm ≥ 25 MiB
       ├─ release `web-<sha>` + asset `web-dist.tar.gz`
       └─ POST Deploy Hook  ──▶  Cloudflare Workers Builds
                                   ├─ tải release đúng sha của commit
                                   ├─ giải nén vào web/dist
                                   └─ npx wrangler deploy
```

Cấu hình một lần trong dashboard, Worker `the-last-harvest` → **Settings → Build**:

| trường | giá trị |
|---|---|
| Root directory | `web` |
| Build command | `npm ci && curl -fsSL -o /tmp/d.tgz "https://github.com/KeiosStarqua/the-last-harvest/releases/download/web-${WORKERS_CI_COMMIT_SHA}/web-dist.tar.gz" && rm -rf dist && mkdir -p dist && tar -xzf /tmp/d.tgz -C dist && test -f dist/index.html` |
| Deploy command | `npx wrangler deploy` |
| Build watch paths | include `deploy/hook-only` (không tồn tại) để push **không** tự build; chỉ Deploy Hook kích hoạt |

Deploy Hook lấy ở **Settings → Builds → Deploy Hooks**, dán vào secret `CF_DEPLOY_HOOK_URL`
(`gh secret set CF_DEPLOY_HOOK_URL`). Hook được gọi ở bước cuối của job `build`, sau khi
asset đã upload xong, nên không có cửa cho race.

Mỗi commit trên `main` sinh một release `web-<sha>` (~25 MB). Dọn định kỳ:
`gh release list` rồi `gh release delete <tag>`.

Vỏ Vite (không dùng Trunk) để Cloudflare Worker chỉ phải phục vụ file tĩnh. `crates/game`
bật thêm feature `webgl2` + `web`; web chạy trên WebGL2 nên không cần SharedArrayBuffer,
`multi_threaded` tự tắt trên wasm. Pointer lock chỉ được cấp sau click đầu tiên, kéo chuột
vẫn xoay được khi chưa khoá. Chi tiết trong
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#web-wasm).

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
