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

Điều khiển: `WASD` đi, chuột nhìn, `Shift` chạy, `E` tương tác (vết nứt, ảnh gia đình,
cửa), `R` nhảy thẳng sang ký ức kế tiếp (để soi art), `H` gọi thứ trong nhà kho, `Esc`
thoát. Trên điện thoại: ngón cái trái là cần điều khiển (kéo lên để tiến), ngón cái
phải để ngoảnh đầu, chạm một cái vào nửa phải là tương tác; máy phải nằm ngang.

Người chơi bắt đầu trong nhà, trước cửa. Ảnh gia đình treo trên tường bắc: đọc nó thì
nhà kho trả lời bằng ba nhịp sáng, nghỉ, rồi ba nhịp nữa. Bước qua vết nứt trong kho để
xuống một tầng ký ức; nhà và kho đổi theo.

## Ký ức

Một seed, bốn thực tại. Vết nứt trên tường bắc đưa Elias xuống một tầng sâu hơn mỗi lần
chạm, rồi quay lại tầng đầu:

| Trạng thái | Ánh sáng | Texture | Cánh đồng |
|---|---|---|---|
| Happy | nắng ấm, sương mỏng | gỗ tươi | 100% |
| Distorted | cháy nắng, sương trắng dày | bạc màu, cháy sáng | 75% |
| Corrupted | tối, xanh lạnh | mục, nứt | 40% |
| Forgotten | gần như đen | chỉ còn vết nứt | 12% |

Nông trại nhớ những gì người chơi làm: mỗi lần bước qua, bãi cỏ quanh cửa kho bị giẫm
rộng thêm, và từ lần thứ hai bóng người đứng sẵn trong kho — mỗi lần một gần hơn.

| Biến môi trường | Tác dụng |
|---|---|
| `HARVEST_SEED` | seed của nông trại (mặc định 42) |
| `HARVEST_MEMORY` | `happy` / `distorted` / `corrupted` / `forgotten` |
| `HARVEST_YAW` | góc nhìn ban đầu, radian (dùng để chụp ảnh) |
| `HARVEST_HORROR` | số giây trước khi sự kiện kinh dị xảy ra (mặc định 25) |
| `HARVEST_SHOT` / `HARVEST_SHOT_WINDOW` | render vài frame, ghi PNG rồi thoát |
| `HARVEST_SHOT_PHASE=1` | chờ đúng lúc bóng người xuất hiện mới chụp |
| `HARVEST_SHOW_HARVESTER=1` | đặt sẵn bóng người trong phòng để soi art |
| `HARVEST_DIPS` | giả lập đã bước qua vết nứt N lần (soi art) |
| `HARVEST_WINDOW=WxH` | ghim kích thước cửa sổ; ảnh chụp headless cần cái này |
| `HARVEST_TOUCH=1` | hiện nút cảm ứng mờ trên desktop để soi art |

## Web (WASM)

```bash
cd web
npm ci
npm run dev        # vite dev server, debug wasm
```

Live: https://the-last-harvest.khoi0941.workers.dev

### Deploy pipeline

GitHub Actions chỉ test, build và phát hành artifact. Máy cá nhân tải artifact về và
deploy bằng Wrangler — không compile WASM, không cần credential Cloudflare trong GitHub,
không dùng Cloudflare Workers Builds, không dùng R2:

```
push main
  └─ GitHub Actions: cargo test/clippy → wasm-bindgen → vite build
       └─ release `v<version>` (từ `[workspace.package]`)
            ├─ asset `the_last_harvest_bg.wasm`   (~24 MiB, Worker stream về)
            └─ asset `web-dist.tar.gz`            (~0.5 MB, không chứa wasm)

laptop
  └─ ./scripts/deploy.sh [tag]
       ├─ `gh release download` (mặc định: release mới nhất)
       ├─ kiểm tra tarball trước khi giải nén (không có đường dẫn tuyệt đối/`..`)
       ├─ kiểm tra index.html, .js, build.json, và không có wasm trong dist
       └─ `npx wrangler deploy`  ──▶  Cloudflare Workers

trình duyệt
  └─ /game.wasm?tag=v0.2.0&sha=<commit>
       └─ Worker stream asset từ GitHub Release, cache ở edge theo sha
```

WASM không nằm trong static assets khi deploy: Cloudflare chặn file asset > 25 MiB, và
wasm Bevy đã ở 24 MiB. Worker (`web/src/worker.js`) stream nó từ release thay vào đó, nên
bundle deploy nhỏ và game được phép vượt 25 MiB. `build.json` do CI ghi vào `dist` mang
`tag` (tên release) và `sha` (commit) — page đọc lúc boot để gọi `init(url)`; cache key
của Worker chứa `sha` vì tag có thể bị build lại, còn SemVer thì không đổi.

Version nằm ở `[workspace.package] version` trong `Cargo.toml`; release mang đúng số đó
(`v0.2.0`, SemVer), không mang hash commit. Push không đổi version chỉ thay asset của
release hiện tại, nên tag vẫn là một mốc phiên bản chứ không phải một build. Muốn cắt
release mới: tăng version rồi push; commit đang build được ghi trong notes của release.

### Deploy từ laptop

Một lần: đăng nhập Wrangler (lưu ở `~/.config/.wrangler`) và cài dependency web.
Script tự chạy `npm ci` nếu thiếu `web/node_modules`, và không đụng tới Rust. Worker ghim
đúng account trong `web/wrangler.jsonc` (`account_id`), nên Wrangler không hỏi lại khi máy
đăng nhập nhiều account.

```bash
cd web && npm ci && npx wrangler login
./scripts/deploy.sh               # release mới nhất
./scripts/deploy.sh v0.2.0        # deploy đúng version (rollback)
./scripts/deploy.sh --dry-run     # tải + kiểm tra, không publish
```

Rollback là deploy lại release `vX.Y.Z` cũ; asset của mỗi version giữ nguyên cho tới khi
chính version đó được build lại. Rollback được từ `v0.2.0` trở đi: `v0.1.0` chỉ có binary
native, không có `web-dist.tar.gz`.

Cloudflare không được tự build khi push Git: tắt **Workers Builds** cho Worker
`the-last-harvest` (Settings → Builds → disconnect Git) và xoá Deploy Hook nếu còn. Không
cần secret `CF_DEPLOY_HOOK_URL` hay `CLOUDFLARE_*` trong GitHub.

Mỗi version trên `main` sinh một release SemVer `v<version>` (~25 MB); asset của release
đó được thay cho tới khi version tăng. Dọn định kỳ: `gh release list` rồi
`gh release delete <tag>` — nhưng giữ lại các version muốn dùng để rollback.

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
