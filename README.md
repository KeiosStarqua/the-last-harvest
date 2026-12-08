# The Last Harvest

Game kinh dị first-person, pixel art sinh hoàn toàn từ code. Bevy 0.20 + Rust. Không có
file ảnh nào trong repo: mỗi bề mặt là kết quả của một `u64` seed cộng với trạng thái ký
ức hiện tại. Bản 0.3.0: bảy chương, ba kết thúc, save.

## Chạy

```bash
cargo run -p the_last_harvest                       # title screen → chơi
HARVEST_PLAY=1 HARVEST_CHAPTER=4 cargo run -p the_last_harvest   # vào thẳng chương 4
cargo run -p asset_lab -- 42 32                     # đổ texture ra target/asset_lab/*.png
cargo test --workspace                              # deterministic, tiling, alpha, corruption, save
```

## Điều khiển

`WASD` đi, chuột nhìn (trên web: click để khoá chuột, kéo vẫn xoay được), `Shift` chạy,
`E` tương tác. `Esc` khi đang chơi: lưu rồi về title; `Esc` ở title: thoát (native).

Trên điện thoại: ngón cái trái là cần điều khiển (kéo lên để tiến), ngón cái phải để
ngoảnh đầu, chạm một cái vào nửa phải là tương tác; máy phải nằm ngang.

Title screen: `Enter` / chạm / click để bắt đầu (hoặc **Continue** nếu có save), `C` để
nạp save, `N` để bắt đầu lại từ chương 1. Dòng dưới cùng là `ENDINGS FOUND n/3`.

## Bảy chương

Cùng một nông trại, cùng một seed. Mỗi chương là một ký ức khác nhau về nó; hình học
không đổi, thứ đổi là bao nhiêu phần còn được nhớ và người chơi được phép làm gì.

| # | Chương | Ký ức | Mục tiêu | Lối ra |
|---|---|---|---|---|
| 1 | HOMECOMING | Distorted | đọc lá thư, lật mặt sau ảnh, tới nhà kho (ba nhịp gõ) | vết nứt sau quầy kho |
| 2 | THE GOOD YEARS | Happy | diều, bánh, bức vẽ trong phòng | vết nứt sau quầy kho |
| 3 | THE EMPTY FIELD | Distorted | ba con bù nhìn ngô trong ruộng | vết nứt giữa sân |
| 4 | THE ANIMAL ROOM | Corrupted | ba cuộn băng, chìa khoá quầy, mở quầy | vết nứt sau quầy (cửa quầy khoá) |
| 5 | MOTHER'S VOICE | Corrupted | bếp lạnh, mề đay, nắp hầm | vết nứt trong hầm |
| 6 | THE HARVEST | Forgotten | cắt ba cái rễ trong hầm | vết nứt trong hầm |
| 7 | THE LAST HARVEST | Corrupted | không có bước nào — chọn một trong ba bàn thờ | — |

Mục tiêu do `objectives.rs` giữ, mỗi bước là một bit cờ. Vết nứt chỉ mở khi **mọi** bước
của chương đã xong; chạm khi chưa xong thì HUD in ra bước còn thiếu. Chương 7 không có
vết nứt, chỉ có ba bàn thờ.

## Ký ức

Một seed, bốn bề mặt. `Chapter::memory()` ánh xạ chương sang một `MemoryKind`; không còn
xoay vòng bằng tay.

| Trạng thái | Chương | Ánh sáng | Texture | Cánh đồng |
|---|---|---|---|---|
| Happy | 2 | nắng ấm, sương mỏng | gỗ tươi | 100% |
| Distorted | 1, 3 | cháy nắng, sương trắng dày | bạc màu, cháy sáng | 75% |
| Corrupted | 4, 5, 7 | tối, xanh lạnh | mục, nứt | 40% |
| Forgotten | 6 | gần như đen | chỉ còn vết nứt | 12% |

Mỗi lần sang chương, bãi cỏ quanh cửa kho bị giẫm rộng thêm (`FarmMemory::dips` = số
chương đã qua). Từ chương 3, Harvester bắt đầu rình ngoài sân; chương 6 nó đứng sẵn trong
hầm.

## Vật phẩm, HUD

Túi đồ chỉ là một `u32` bit: Letter, Kite, Pie, Drawing, ba Corn Doll, ba Tape, Stall Key,
Locket, ba Root, và DRAWING IV (bức vẽ thứ tư, chỉ có trong hầm ở chương 6).

HUD của chương đang chơi, từ trên xuống: `CH.n  TÊN CHƯƠNG`, dòng mục tiêu hiện tại, gợi ý
`E - ...` khi có thứ trong tầm, một dòng chữ kể chuyện (7 giây), và góc dưới trái là
`CARRYING ...` (bốn tên đầu, phần còn lại `+N`). Vào chương có card tên chương 3.2 giây.

Chữ được vẽ bằng font bitmap 3x5 sinh trong code (`hud.rs`), không có font asset và không
dùng `bevy_text`.

## Kết thúc

Ba bàn thờ trong kho ở chương 7:

| Kết thúc | Tên | Prompt | Điều kiện |
|---|---|---|---|
| True | LET IT REST | DESTROY THE RIFT | — |
| Bad | THE NEW FARMER | STAY FOR DINNER | — |
| Secret | THE FIRST MEMORY | READ THE FOURTH FIGURE | đã nhặt DRAWING IV trong hầm chương 6 |

Mỗi kết thúc là một chuỗi dòng chữ; `E`/chạm để sang dòng tiếp, 8 giây tự chạy. Hết dòng
thì về title, run bị xoá nhưng số kết thúc đã thấy được giữ và hiện ở title.

## Lưu

Một dòng text: `TLH1;seed;chapter;flags;items;endings`. Save hỏng, thiếu field hoặc chương
ngoài 1..7 bị từ chối (không panic), game quay về title như chưa có save.

| Nền tảng | Nơi lưu |
|---|---|
| Native | `~/.local/share/the-last-harvest/save.txt` (đổi bằng `HARVEST_SAVE`) |
| Browser | `localStorage`, key `the-last-harvest.save` |

Autosave khi vào chương, khi nhặt vật/đặt cờ, khi `Esc` về title, và khi chạm bàn thờ.

## Biến môi trường

| Biến | Tác dụng |
|---|---|
| `HARVEST_SEED` | seed của nông trại (mặc định 42) |
| `HARVEST_PLAY=1` | bỏ title screen, vào thẳng mode chơi |
| `HARVEST_CHAPTER=1..7` | chương bắt đầu (chỉ có tác dụng khi có `HARVEST_PLAY`) |
| `HARVEST_SAVE` | đường dẫn save khác (native) |
| `HARVEST_YAW` | góc nhìn ban đầu, radian (dùng để chụp ảnh) |
| `HARVEST_HORROR` | số giây trước scare kịch bản, mặc định 25 (chương 1–3) |
| `HARVEST_SHOT` | render 180 frame, ghi đúng target 320x180 ra PNG rồi thoát |
| `HARVEST_SHOT_WINDOW` | ghi cả cửa sổ thay vì target; phải đặt `HARVEST_SHOT` cùng lúc vì `Shot` chỉ được tạo khi biến đó tồn tại |
| `HARVEST_SHOT_PHASE=1` | chờ đúng lúc bóng người xuất hiện mới chụp |
| `HARVEST_SHOW_HARVESTER=1` | đặt sẵn bóng người trong phòng để soi art |
| `HARVEST_WINDOW=WxH` | ghim kích thước cửa sổ; ảnh chụp headless cần cái này |
| `HARVEST_TOUCH=1` | hiện nút cảm ứng mờ trên desktop để soi art |

## Âm thanh

Không có file âm thanh. `web/src/audio.js` tổng hợp toàn bộ bằng Web Audio: 10 cue
(`step`, `knock`, `whisper`, `pickup`, `rift`, `stinger`, `door`, `heart`, `earth`, `bell`)
và 6 bed (`title`, `happy`, `distorted`, `corrupted`, `forgotten`, `ending` — game mới dùng
5 cái đầu). Rust gọi qua
`js-sys`/`web-sys` trong `audio.rs`; bản native giữ nguyên system nhưng im lặng. `bevy_audio`
vẫn không được compile (cần `libasound`, và tốn vài MB wasm).

## Web (WASM)

```bash
cd web
npm ci
npm run dev        # vite dev server, debug wasm
```

Live: https://the-last-harvest.khoi0941.workers.dev

### Deploy pipeline

Push lên `main` là đủ. CI tự tính version từ Conventional Commits, build, rồi publish một
release **bất biến**; Worker đọc release mới nhất lúc chạy, nên không phải deploy lại
Cloudflare khi chỉ đổi game — không cần credential Cloudflare trong GitHub, không dùng
Cloudflare Workers Builds, không dùng R2:

```
push main  ── commit `feat:`/`fix:`/`feat!:` quyết định version kế tiếp
  └─ GitHub Actions: cargo fmt/clippy/test → wasm-bindgen → wasm-opt → vite build
       ├─ scripts/next-version.sh        version từ commits sau release trước
       ├─ scripts/release-manifest.sh    manifest.json (path → asset, mime, sha256)
       └─ release `v<version>`            draft → upload đủ file → publish
            ├─ index.html, build.json, assets/**.js|.wesl, game.wasm ...
            └─ manifest.json              Worker dùng để phục vụ đúng bản

trình duyệt
  └─ /                    Worker đọc manifest mới nhất (cache 60 s), trả index.html
                          + cookie ghim version cho các request sau
  └─ /assets/...          đúng release trong cookie: không trộn wasm với glue
  └─ /game.wasm?tag=..&sha=..
                          stream 20 MB từ release, cache theo tag + sha
```

Mỗi release là bất biến: tag đã publish thì CI **fail** nếu build lại cùng version (chỉ
draft dở dang của lần chạy lỗi mới bị xoá). Vì vậy lịch sử release luôn khớp với đúng một
commit; version không tăng tay, không tạo tag tay.

`scripts/next-version.sh` đọc commit subject từ release trước: `feat!:`/`!:` hoặc
`BREAKING CHANGE` → major, `feat:` → minor, còn lại (kể cả `docs:`, `chore:`) → patch.
Version đó được ghi vào `Cargo.toml` **trên runner** (repo không cần commit bump), nên
`build.json` và wasm mang đúng số của tag.

Worker cache: manifest `latest` 60 s (release mới tới người chơi trong khoảng đó), manifest
theo tag và mọi asset thì vĩnh viễn, vì tag không bao giờ bị ghi đè. Khi GitHub lỗi, Worker
vẫn phục vụ manifest đã cache; release không có `index.html`/`game.wasm` trong manifest bị
coi là không hợp lệ (502) chứ không trả trang nửa vời.

### Deploy Worker (một lần, và chỉ khi `worker.js` đổi)

Một lần: đăng nhập Wrangler (lưu ở `~/.config/.wrangler`) và cài dependency web.
Script tự chạy `npm ci` nếu thiếu `web/node_modules`, và không đụng tới Rust. Worker ghim
đúng account trong `web/wrangler.jsonc` (`account_id`), nên Wrangler không hỏi lại khi máy
đăng nhập nhiều account.

```bash
cd web && npm ci && npx wrangler login
./scripts/deploy.sh            # kiểm manifest release mới nhất, deploy Worker
./scripts/deploy.sh --dry-run  # kiểm + in bundle, không publish
```

Rollback không cần deploy: mở `?v=v0.2.0` (hoặc bất kỳ URL con nào) để ghim về version cũ,
`?v=` trên `/` cũng ghim session đó. Chỉ các release sau khi gateway lên mới có
`manifest.json`; release cũ hơn (đến `v0.3.0`) vẫn nằm trong GitHub nhưng không phục vụ
được qua Worker.

Kiểm tra Cloudflare (Worker, cache, log) thì dùng `cf` CLI — đã đăng nhập sẵn, không cần
Wrangler login. Wrangler chỉ dùng cho đúng một việc: `wrangler deploy` trong
`scripts/deploy.sh`.

Cloudflare không được tự build khi push Git: tắt **Workers Builds** cho Worker
`the-last-harvest` (Settings → Builds → disconnect Git) và xoá Deploy Hook nếu còn. Không
cần secret `CF_DEPLOY_HOOK_URL` hay `CLOUDFLARE_*` trong GitHub.

Release cũ giữ nguyên và đó là dữ liệu rollback — đừng xoá trừ khi chắc không cần quay lại.

Vỏ Vite (không dùng Trunk): `dist` được đóng gói vào release, Worker chỉ đọc manifest
rồi stream file về. `crates/game`
bật thêm feature `webgl2` + `web`; web chạy trên WebGL2 nên không cần SharedArrayBuffer,
`multi_threaded` tự tắt trên wasm. Pointer lock chỉ được cấp sau click đầu tiên, kéo chuột
vẫn xoay được khi chưa khoá. Chi tiết trong
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#web-wasm).

## Cấu trúc

```
crates/procedural   harvest-engine: noise, palette, texture, sprite, corruption (không dependency)
crates/game         Bevy app: flow chương, objectives, content, HUD bitmap, audio bridge
crates/game/assets  shaders/rift.wesl (WESL, biên dịch lúc chạy) — asset duy nhất
tools/asset_lab     render texture ra PNG để soi bằng mắt
web/src             index.html, main.js, audio.js, worker.js (gateway phục vụ release)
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
