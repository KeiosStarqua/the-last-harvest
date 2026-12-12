# Kiến trúc

## Nguyên tắc

1. **Asset là hàm, không phải file.** `(seed, GenerationContext) -> PixelImage`. Không có
   PNG/texture/âm thanh/font nào trong repo. Nếu cần hình, viết generator. Shader là code,
   nên nằm ở `crates/game/assets/shaders/`.
2. **Generator thuần.** Không đọc `Time`, không đọc ECS, không random toàn cục. Mọi ngẫu
   nhiên đi qua `noise.rs` (`hash64`, `value_noise`, `fbm`) hoặc `Rng(seed)`.
3. **Thẩm mỹ nằm ở palette, không ở code.** Muốn đổi phong cách thì sửa ramp trong
   `crates/procedural/src/palette.rs`, không sửa vòng lặp sinh pixel.
4. **Tile phải liền.** Mọi noise wrap theo chu kỳ lattice, texture 16/32/64 đều ghép được
   không thấy đường nối.
5. **Corruption là một pass duy nhất**, không phải một bộ texture riêng cho mỗi giai đoạn
   ký ức. Pass này giữ nguyên alpha, nên sprite trong suốt vẫn trong suốt.
6. **Nhịp kinh dị viết tay.** Procedure sinh ra căn nhà; nó không quyết định lúc nào đèn
   tắt.
7. **Chữ và tiếng cũng là code.** HUD dùng font bitmap 3x5 sinh trong `hud.rs` (không
   `bevy_text`, không font asset). Âm thanh do Web Audio tổng hợp trong `web/src/audio.js`
   (`bevy_audio` không được compile).
8. **Save là text.** Một dòng `TLH1;seed;chapter;flags;items;endings`; hỏng thì từ chối,
   không panic.

## Luồng dữ liệu

```
Chapter (game.rs)
   │
   ├─> Chapter::memory() -> MemoryKind
   │        └─> MemoryState { seed, kind, resolution }
   │              ├─> GenerationContext { corruption, memory_age, time_of_day, resolution }
   │              ├─> TextureKind::generate() -> Image -> StandardMaterial
   │              └─> RiftMaterial::params (seed, corruption) -> rift.wesl
   │
   ├─> objectives::steps() -> Step { flag, text }      (gates)
   ├─> content::apply()   -> Visibility của Prop + vị trí vết nứt
   └─> hud::draw()        -> chương, mục tiêu, prompt, túi đồ
```

Trong Bevy, `world::rebuild` chạy khi `MemoryState` bị sửa: sinh lại ảnh, gán vào
`StandardMaterial` đang có, cập nhật uniform của rift. Không respawn gì. `MemoryState` chỉ
bị sửa ở `game::apply_enter`, tức lúc đổi chương.

## Vòng đời một run

`Game { mode, chapter, seed, endings_seen, save_available, pending, ending, ... }` là
resource duy nhất giữ vị trí trong run.

- `Mode::Title`: `game::menu` đọc phím. `Enter`/`Space`/chạm/click = bắt đầu (Continue nếu
  có save), `C`/`L` = nạp save, `N` = run mới, `Esc` = thoát (native).
- `Mode::Playing`: `Esc` lưu rồi về title. `interact` sinh `Use`, `game::use_act` áp tất cả
  thay đổi (cờ, túi đồ, cửa, dịch chuyển, kết thúc) trong một chỗ.
- `Mode::Ending`: `game::menu` chạy các dòng chữ, hết thì cộng bit kết thúc, lưu, về title.
- Chuyển chương: `Enter(chapter)` → `game::travel` mờ dần sang đen → `game::apply_enter`
  đặt memory, spawn point, hướng nhìn, cửa, bed, autosave → mờ dần ra.

`reset_run` xoá `Progress` + `Inventory`; `continue_run` nạp lại đúng hai bitmask từ save.

## Render pixel

Camera 3D (cuboid, PBR, fog) → `RenderTarget::Image` 320x180, `Msaa::Off`. Camera 2D
order 1 vẽ ảnh đó bằng `Sprite` phóng to, sampler nearest, `Projection` khoá cứng
`ScalingMode::Fixed` để ảnh phủ đúng cửa sổ. Không có post-process shader.

Target có chiều cao theo tỉ lệ cửa sổ (`fit_render_target`, làm tròn 8 px), nên điện thoại
dọc ra một dải 320 px cao thay vì hình 16:9 bị kéo. HUD và pad cảm ứng nằm trên camera 2D,
vẽ sau ảnh nên vẫn sắc nét.

## Sprite và shader

- `CornGenerator` và `HarvesterGenerator` vẽ lên buffer trong suốt (`new_transparent`,
  `line`). Material: `alpha_mode: Mask(0.5)`, `cull_mode: None`, `unlit: true`,
  `NotShadowCaster`. Bóng người được billboard về phía camera mỗi frame.
- `rift.wesl` là material riêng (`RiftMaterial`), tính toàn bộ vết nứt theo `uv` +
  `globals.time`: đường nứt cong theo noise, vân tím bò lên, alpha trong suốt ở rìa nên
  không thấy khung chữ nhật. Ở corruption > 0.5 có thêm slice glitch.
- Đèn rim lạnh chỉ bật trong lúc bóng người xuất hiện, để silhouette đen đứng trước tường
  sáng.

## Vật thể tương tác và hoạt ảnh

`models.rs` dựng mọi thứ bấm được từ năm mesh đơn vị (hộp, trụ, nón, cầu, vành) và các
material màu, nên vẫn không có model file nào trong repo. Công thức là dữ liệu thuần
(`Part`: primitive + scale/offset/rotation + material); `spawn_*` chỉ gắn các mảnh làm
con của prop, nên `Prop` vẫn giữ quyền `Visibility` và `content::apply` không phải biết
đến model.

- **Nhặt được**: thư, diều, bánh, bức vẽ, ba búp bê ngô, ba băng cối, chìa, mề đay, ba
  rễ, bức vẽ thứ tư. Vật rời có `Hover` (nhấp nhô ±3 cm, xoay chậm); bức vẽ trên tường
  đứng yên.
- **Bàn thờ, bếp, nắp hầm**: model riêng. Phần phát sáng dùng chung bốn material `Glow`;
  `models::pulse_glow` thở chúng theo thời gian nên bàn thờ không còn là khối tĩnh.
- **Gió**: `world::sway_corn` nghiêng từng cây ngô quanh hướng đã lưu (`CornStalk::yaw`).
  Một sóng chậm lan chéo cánh đồng cộng một gợn nhanh, nên cả ruộng không đung đưa cùng
  nhịp.
- **Harvester**: nhấp nhô theo quãng đường đã đi (`Stalker::travelled`); cửa vẫn quay
  như cũ.

## Chương, mục tiêu, nội dung

Ba file, ba trách nhiệm:

- `objectives.rs`: `Flag` là 21 bit (`Letter` … `Secret`), `Progress { bits: u64 }` là tập
  cờ. `steps(chapter)` trả danh sách bước hiển thị; `complete` đúng khi mọi bước đã xong.
  Chương 7 trả danh sách rỗng nên `complete` luôn đúng — nhưng chương 7 không có vết nứt,
  chỉ có bàn thờ, nên "hoàn thành" không dẫn tới đâu.
- `content.rs`: mọi vật thể riêng của chương được spawn **một lần** lúc setup (pickup, bếp,
  nắp hầm, bức vẽ thứ tư, ba bàn thờ, quầy khoá). `Prop { chapter, item, requires }` giữ
  chương và điều kiện; `content::apply` chỉ lật `Visibility` và dời vết nứt. Nhờ vậy load
  save không nhân đôi vật phẩm, và không có level nào phải dựng lại.
- `game.rs`: `Chapter` là enum 7 giá trị, sở hữu tiêu đề, memory, spawn, yaw, vị trí vết
  nứt, độ hung hãn của Harvester, câu mở đầu, và bed nhạc.

Cửa quầy (`DoorKind::Stall`) là cổng của chương 4: `apply_enter` đặt `locked` khi thiếu
`StallKey` và chỉ chương 4 mới khoá. Các chương khác cửa mở vì vết nứt nằm phía sau nó.

## Hệ ký ức

`memory.rs`. Một `u64` seed dùng cho cả bốn thực tại — thứ đổi không phải nông trại mà là
bao nhiêu phần của nó còn được nhớ.

- `MemoryKind::{Happy, Distorted, Corrupted, Forgotten}` không còn xoay vòng. `Chapter::memory()`
  ánh xạ: 1 Distorted, 2 Happy, 3 Distorted, 4–5 Corrupted, 6 Forgotten, 7 Corrupted.
  Mỗi kind trả `corruption/age/daylight` cho `GenerationContext`, cộng sương, ambient, nắng
  và tỉ lệ ngô còn lại.
- `MemoryState { seed, kind, resolution }` — `context()` suy ra mọi tham số từ `kind`, nên
  `world::rebuild` không phải biết gì về ký ức; nó chỉ thấy texture đổi.
- `FarmMemory { dips }` sống ngoài mọi lần chuyển và được đặt bằng `chapter.index() - 1`:
  `clearing()` nới bán kính cỏ bị giẫm quanh cửa kho, nên chương càng sâu bãi giẫm càng
  rộng.
- Bước qua: `Passing { fade, walking }`. `game::travel` làm mờ sang đen (0.45s), đổi
  `state.kind` + `dips`, rồi mở lại (0.7s). Người chơi đứng yên tại chỗ; chỉ khi đổi chương
  mới teleport tới `chapter.spawn()`.
- Tương tác: `E` trên bàn phím, chạm-không-kéo ở nửa phải trên điện thoại (`TouchAxes::tap`).
- Nút cảm ứng: hai vòng mờ ở hai góc dưới cùng một núm chạy theo ngón cái
  (`touch::draw_controls`). Chỉ hiện sau lần chạm đầu (`TouchAxes::seen`), nên chuột không
  thấy gì; `HARVEST_TOUCH=1` bật sẵn để soi art trên desktop.

## HUD

`hud.rs`. Toàn bộ chữ trong game là một texture atlas: mỗi ký tự là 5 dòng × 3 pixel, xếp
cạnh nhau trong một cell 4x5, sample nearest. Lúc setup, `hud::setup` vẽ atlas và spawn
`POOL = 640` sprite; `hud::draw` biến các `Line` của frame thành glyph (rect + scale +
màu), sprite thừa bị ẩn. Không có mesh chữ, không có `bevy_text`, nên wasm không phải mang
font và mọi thứ giữ đúng độ phân giải 320x180.

Nội dung theo mode:

- Title: tên game, tagline, `ENTER OR TAP - CONTINUE` / `BEGIN`, `N - BEGIN AGAIN` khi có
  save, `ENDINGS FOUND n/3`.
- Playing: `CH.n TITLE`, dòng mục tiêu (`objectives::objective_line`), prompt `E - ...`
  theo `Reach`, message 7 giây, `CARRYING ...` (4 tên + `+N`), card tên chương 3.2 giây.
- Ending: tiêu đề kết thúc, một dòng truyện, `n/total   E - CONTINUE`.

`Reach` do `interact::sense` ghi: vật gần nhất, còn hiện, đúng chương, trong 2.8 m và trong
nón 0.75. Crosshair đổi màu/kích thước theo `Reach`, và giờ áp cho mọi thứ bấm được chứ
không riêng vết nứt.

## Âm thanh

`audio.rs` chỉ là cầu nối. Rust phát `Sfx`/`SetBed`; `audio::publish` gọi
`window.harvestAudio.cue(name)` / `.ambience(name)` qua `js-sys`/`web-sys`. Bản native dùng
`bridge` rỗng: cùng system, cùng thứ tự, không tiếng.

- Cue (10): `step`, `knock`, `whisper`, `pickup`, `rift`, `stinger`, `door`, `heart`,
  `earth`, `bell`.
- Bed: `audio.js` dựng 6 (`title`, `happy`, `distorted`, `corrupted`, `forgotten`,
  `ending`); game mới gửi 5 cái đầu — `ending` có sẵn nhưng chưa dùng. Chương tự chọn bed
  qua `Chapter::bed()`.
- `audio.js` dựng mọi âm bằng oscillator + noise + convolver (impulse sinh tại chỗ). Seed
  của Rust làm seed cho xorshift tạo noise, nên bed deterministic theo seed.
- Bước chân do `audio::footsteps` tự đếm (0.47s đi, 0.31s chạy) thay vì đẩy message mỗi
  bước.
- Mobile chỉ mở được AudioContext sau gesture: JS gắn listener `pointerdown`, `keydown`,
  `visibilitychange` để `resume()`.

## Lưu

`save.rs`. `Save { seed, chapter, flags, items, endings }` ↔ một dòng text. `decode` từ chối
sai version (`TLH1`), thiếu field, số hỏng, hoặc chương ngoài 1..7; field lạ ở cuối được bỏ
qua. Native ghi `~/.local/share/the-last-harvest/save.txt` (hoặc `HARVEST_SAVE`), browser
ghi `localStorage["the-last-harvest.save"]`. Autosave: vào chương, nhặt vật/đặt cờ, pause,
chạm bàn thờ, kết thúc. Test không bao giờ ghi đè save thật (`#[cfg(test)]` chặn trong
`game::autosave`).

## Nhà, cửa, va chạm

`house.rs`. Nhà nằm ở z = 12..22, hai phòng ngăn bởi vách z = 17, cửa quay quanh bản lề
(x = -1.3) nên mở/đóng bằng cách xoay pivot, không phải đổi mesh.

- **Collision**: `Colliders { walls, doors }`, mỗi cái là một `Aabb` trên mặt phẳng. Khối
  đứng mới chặn (bỏ qua sàn/trần vì `size.y < 1.0`). `move_with_collision` thử từng trục
  riêng để trượt dọc tường thay vì dính. Không có physics crate; đây là toàn bộ va chạm
  của game.
- **Cửa động**: `sync_doors` dựng lại danh sách `doors` mỗi frame từ pivot đang quay
  (`door_aabb` chiếu slab theo yaw), nên khi cửa đóng nó chặn đúng ô cửa, khi mở thì không.
  Mesh và collider không thể lệch nhau.
- **Tương tác**: `Interactable { act, chapter }` là component duy nhất đánh dấu thứ bấm
  được; `Act` là enum verb (`Photo`, `Stove`, `Hatch`, `Rift`, `Door`, `Pick(item)`,
  `Altar(ending)`). `interact::sense` chọn mục gần nhất trong 2.8 m và trong góc nhìn;
  crosshair và prompt đổi theo `Reach`.
- **Ảnh gia đình**: `TextureKind::Photo` vẽ ba người; `ctx.corruption` xoá mặt trước
  (mắt → đầu đặc → không đầu → chỉ còn vệt mờ). Cùng một generator, bốn mức ký ức.
- **Tiếng gõ**: `house::knocks` bật một `PointLight` riêng treo trên cửa kho — ba nháy, nghỉ
  1.1 s, ba nháy — và phát cue `knock` ở mỗi nhóm. Chỉ chương 1, chỉ sau khi đọc mặt sau
  ảnh. Sáu nhịp xong thì đặt cờ `Knocks`, mở bước cuối của chương 1.
- **Nhà đổi theo ký ức**: `apply_house` đổi độ nghiêng/độ hiện của ảnh. Đồ đạc đứng yên:
  collider và marker tương tác được dựng từ đúng vị trí đó, nên dịch mesh sẽ làm chúng lệch
  nhau. Cửa không còn tự đóng/mở theo ký ức — chúng là việc của người chơi và của cổng
  chương.

## Harvester

`harvester.rs` là state machine thứ hai, tách khỏi `horror.rs` (cái đó là scare script).
`Stalk::{Dormant, Watching, Approaching, Retreating}`; nó chỉ đi khi người chơi **không**
nhìn (nón ±35°), dừng cách 2.5 m, và lùi khi bị nhìn gần. `Chapter::aggression()` quyết định
nó có mặt và đi nhanh đến đâu (chương 1–2 và 5: 0; 3: 1.0; 4: 0.7; 6: 1.4; 7: 0.5).

Nó không còn đi xuyên tường: `step_toward` chia trục và hỏi `Colliders` với bán kính 0.4 m,
nên nó trượt dọc tường và không qua được tường hay cửa đóng. Không có navmesh; đây là
đường thẳng có trượt. Chạm người chơi (≤ 1.1 m, lúc không bị nhìn) phát `Caught`:
`game::caught` đưa người chơi về `chapter.spawn()`, không có màn hình chết. Ở chương 6 nó
chờ sẵn trong góc hầm vì hầm quá nhỏ cho màn xuất hiện 10 m.

## Horror director

`horror.rs` là state machine nhỏ: `Waiting → Darkness (2.5s) → Apparition (4s) → Settled`.
Khi vào Apparition, bóng người được đặt ở `player + forward * 4m` (clamp trong tường), đèn
chính giảm còn 0.3, rim light bật. Nó chỉ chạy ở chương 1–3; từ chương 4 trở đi scare là
Harvester đang rình, không phải apparition. `HARVEST_HORROR` đổi thời điểm, `H` kích hoạt
sớm khi còn `Waiting`.

## Kết thúc

`Ending::{True, Bad, Secret}`, mỗi cái một bit trong `endings_seen`. Ba `Prop` bàn thờ ở
chương 7; bàn thứ ba có `requires: Some(Flag::Secret)` nên chỉ hiện sau khi nhặt DRAWING IV
trong hầm chương 6. `Act::Altar(ending)` chuyển sang `Mode::Ending`, phát cue tương ứng, và
lưu ngay (bit kết thúc + tiến trình hiện tại). Hết dòng chữ: lưu `chapter: 1, flags: 0,
items: 0` cùng `endings`, về title — run kết thúc, thành tích ở lại.

## Web (WASM)

`web/src/main.js` đọc `./build.json` (tag + sha + route wasm), tải wasm theo từng chunk để
đếm byte cho thanh tiến trình trong `#boot`, rồi đưa `Response` đó cho `init`. Nếu không có
`build.json` (vite dev) thì `init` tự lấy wasm Vite phát ra cạnh module. Màn hình chờ chỉ
tan khi Rust gọi `window.harvestBoot.done()` ở cuối `setup_scene` — wasm đã compile và nông
trại đã sinh xong — nên không còn khoảng đen giữa tải và frame đầu. Worker
`web/src/worker.js` là gateway phục vụ **cả** trang: nó đọc `manifest.json` của một release
(`.../releases/latest/download/manifest.json`, cache 60 s), trả `index.html` kèm cookie ghim
version, rồi phục vụ mọi asset — JS glue, shader, wasm — từ đúng release đó, cache vĩnh viễn
theo tag. Nhờ vậy wasm và glue không bao giờ lẫn build; `?v=vX.Y.Z` ghim một request về
version cũ để rollback. `/game.wasm` vẫn kiểm `tag`/`sha`, ép `content-type:
application/wasm`, xoá `content-disposition` và stream thẳng từ release, không buffer. Lỗi
upstream: manifest cũ đã cache vẫn được dùng, release thiếu `index.html`/`game.wasm` trả
502 chứ không trả trang nửa vời; không cache lỗi.

Vì vậy `dist` **không được** chứa wasm khi Vite build; CI kiểm tra điều đó và in kích thước
wasm mỗi build, rồi publish từng file thành release asset (`/` trong path đổi thành `__`). `wasm-opt -Oz` chạy trong `npm run wasm` sau `wasm-bindgen`. Profile `web` trong
`Cargo.toml` là `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`,
`panic = "abort"`.

## Đã có

| Thành phần | Trạng thái |
|---|---|
| Noise wrap + fbm | xong, có test |
| Palette + grade theo memory_age/time_of_day | xong |
| Generator: wood, grass, dirt, stone, rift, corn, harvester, photo | xong, có test |
| Alpha trong sprite + corruption giữ alpha | xong, có test |
| Asset lab PNG (sheet + sprite) | xong |
| FPS controller, fog, đèn nhấp nháy | xong |
| Nhà kho + nhà hai phòng từ mesh code, cánh đồng ngô | xong |
| Rift bằng WESL, dời theo chương | xong |
| Bảy chương có mục tiêu và cổng | xong, có test |
| Một hình học dùng chung, bốn bề mặt ký ức theo chương | xong, có test |
| Vật phẩm + túi đồ bitmask | xong, có test |
| Mô hình vật phẩm từ mesh nguyên thuỷ (không model file) | xong, có test |
| Hoạt ảnh idle: nhấp nhô, xoay, glow thở, ngô lay, bước Harvester | xong, có test |
| Ba kết thúc, kết thúc ẩn cần DRAWING IV | xong, có test |
| Save TLH1 native + localStorage, autosave | xong, có test |
| HUD font bitmap 3x5, title/ending screen | xong, có test |
| Âm thanh Web Audio (10 cue, 6 bed), native im lặng | xong |
| Cửa đóng chặn đường, cửa quay | xong, có test |
| Harvester rình, trượt theo tường, chạm thì respawn | xong, có test |
| Nút cảm ứng mờ cho mobile (ring + núm) | xong, có test |
| Màn hình chờ web: tiến trình tải wasm, chờ sinh nông trại, nút thử lại | xong |

## Chưa có

- Bảy bản đồ riêng: cả bảy chương dùng **một** hình học nông trại, khác nhau ở bề mặt,
  ánh sáng, sương, vật thể và cổng. Đây là lựa chọn thiết kế ("cùng nông trại, nhớ sai"),
  không phải bản dựng dở — nhưng nó cũng là giới hạn: không có phòng mới nào để khám phá.
- Âm thanh native: bản desktop im lặng hoàn toàn. Chỉ browser có tiếng.
- Avian Physics: chưa cần, controller và Harvester đang dùng AABB tự viết.
- Navmesh cho Harvester: nó đi thẳng và trượt theo tường; một cái bàn hay góc hẹp có thể
  làm nó kẹt.
- Tay cầm / gamepad: chỉ bàn phím, chuột và cảm ứng.
- Normal/roughness map sinh từ cùng scalar field.
- Nhiều seed / nhiều vùng của nông trại; preset RON.

## Cạm bẫy đã gặp

- `AmbientLight` ở Bevy 0.20 là component trên camera; resource là `GlobalAmbientLight`.
- `RenderTarget::Image` nhận `ImageRenderTarget` (dùng `.into()` từ handle).
- `MouseMotion` đọc bằng `MessageReader`, không phải `EventReader`.
- `DirectionalLight`/`PointLight` dùng `shadow_maps_enabled`, không phải `shadows_enabled`.
- Sprite của Bevy 0.20 vẽ qua **một quad dùng chung đã nén**; trên Adreno/ANGLE
  WebGL2 (điện thoại Android) quad đó vẽ mỗi sprite thành một khối màu duy nhất, nên chữ
  HUD thành ô vuông và ảnh render target thành đen. `lib.rs::uncompress_sprite_quad` thay
  quad bằng hình chữ nhật không nén ngay trước frame đầu (bevy#26244).
- Bevy default features kéo theo `bevy_audio` (alsa) và `bevy_gilrs` (udev); cả hai không
  có trong container này nên feature list được chọn tay trong `crates/game/Cargo.toml`.
  `bevy_text` cũng không bật: HUD tự vẽ font.
- Sprite 2D phóng to cần `ScalingMode::Fixed`, nếu không ảnh bị letterbox.
- Prop cha không có `Mesh3d` phải spawn kèm `Visibility` tường minh; `content::apply` và
  `interact::sense` query component đó nên thiếu nó là prop vô hình với gameplay. Model
  gắn làm con để visibility của cha được kế thừa.
- Entity spawn với `Visibility::Hidden` rồi bật lại bằng tay rất dễ sai; thay vào đó
  park nó ngoài thế giới (y = -50) và chỉ di chuyển. Cùng quy ước cho Harvester, Watcher,
  apparition và vết nứt khi chương không có.
- Cửa là pivot quay, không phải mesh đổi hình: collider phải dựng lại từ pivot
  (`sync_doors`) mỗi frame, nếu không người chơi đi xuyên cánh cửa đang đóng.
- Asset path của Bevy lấy theo `CARGO_MANIFEST_DIR` khi chạy bằng `cargo run`, nhưng lấy
  theo thư mục binary khi chạy trực tiếp → bản phát hành phải có `assets/` cạnh binary.
- Touch trên web đến dưới dạng **CSS px** còn `Window::width()` là logical (CSS /
  devicePixelRatio). Chia nửa màn hình phải dùng đơn vị logic, nếu không trên máy DPR 3 thì
  cả màn hình rơi vào nửa "nhìn" và người chơi chỉ xoay được đầu.
- Chrome sinh thêm mouse event giả cho mỗi cú chạm; nếu vừa cộng `MouseMotion` vừa cộng
  delta touch thì tốc độ xoay gấp đôi → bỏ qua mouse khi `TouchAxes::active`.
- Điện thoại dọc: canvas backing không co theo chiều dọc, game nằm trong một dải 16:9 →
  `#rotate` trong `web/index.html` che và yêu cầu xoay máy thay vì phóng méo hình.
- Camera 2D `Fixed { 1280, 720 }` kéo giãn theo cửa sổ, nên một hình tròn vẽ bằng world
  unit bị méo theo tỉ lệ màn hình; HUD cảm ứng phải đặt và đo theo pixel màn hình
  (`WINDOW / window.size`).
- `AudioContext` bị treo cho tới gesture đầu tiên trên mobile; nếu chỉ `resume()` lúc
  `start()` thì bed title không bao giờ kêu.
- `HARVEST_SHOT_WINDOW` một mình không làm gì: `Shot` chỉ được chèn khi `HARVEST_SHOT` có
  giá trị, nên phải đặt cả hai.
