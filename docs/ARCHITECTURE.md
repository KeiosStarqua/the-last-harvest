# Kiến trúc

## Nguyên tắc

1. **Asset là hàm, không phải file.** `(seed, GenerationContext) -> PixelImage`. Không có
   PNG/texture file nào trong repo. Nếu cần hình, viết generator. Shader là code, nên
   nằm ở `crates/game/assets/shaders/`.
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

## Luồng dữ liệu

```
MemoryState (seed, corruption)
      │
      ├─> GenerationContext { corruption, memory_age, time_of_day, resolution }
      │
      ├─> TextureKind::generate()
      │        ├─ Wood / Grass / Dirt / Stone / Rift : field() → palette ramp → grade()
      │        └─ Corn / Harvester                  : vẽ hình lên nền trong suốt
      │                       └─> corrupt(): shear, chroma split, bleed, dead pixel,
      │                                      drain, scanline (alpha giữ nguyên)
      │
      ├─> Image (Nearest + Repeat) ──> StandardMaterial (opaque hoặc Mask(0.5))
      └─> RiftMaterial::params (seed, corruption) ──> rift.wesl
```

Trong Bevy, `world::rebuild` chạy khi `MemoryState` bị sửa: sinh lại ảnh, gán vào
`StandardMaterial` đang có, cập nhật uniform của rift. Không respawn gì.

## Render pixel

Camera 3D (cuboid, PBR, fog) → `RenderTarget::Image` 320x180, `Msaa::Off`. Camera 2D
order 1 vẽ ảnh đó bằng `Sprite` phóng to, sampler nearest, `Projection` khoá cứng
`ScalingMode::Fixed` để ảnh phủ đúng cửa sổ. Không có post-process shader.

## Sprite và shader

- `CornGenerator` và `HarvesterGenerator` vẽ lên buffer trong suốt (`new_transparent`,
  `line`). Material: `alpha_mode: Mask(0.5)`, `cull_mode: None`, `unlit: true`,
  `NotShadowCaster`. Bóng người được billboard về phía camera mỗi frame.
- `rift.wesl` là material riêng (`RiftMaterial`), tính toàn bộ vết nứt theo `uv` +
  `globals.time`: đường nứt cong theo noise, vân tím bò lên, alpha trong suốt ở rìa nên
  không thấy khung chữ nhật. Ở corruption > 0.5 có thêm slice glitch.
- Đèn rim lạnh chỉ bật trong lúc bóng người xuất hiện, để silhouette đen đứng trước tường
  sáng.

## Hệ ký ức

`memory.rs`. Một `u64` seed dùng cho cả bốn thực tại — thứ đổi không phải nông trại mà là
bao nhiêu phần của nó còn được nhớ.

- `MemoryKind::{Happy, Distorted, Corrupted, Forgotten}` là một vòng tròn: `next()` xuống
  một tầng, hết Forgotten quay về Happy. Mỗi kind trả về `corruption/age/daylight` cho
  `GenerationContext`, cộng thêm sương, ambient, nắng và tỉ lệ ngô còn lại.
- `MemoryState { seed, kind }` — `context()` suy ra mọi tham số từ `kind`, nên `world::rebuild`
  không phải biết gì về ký ức; nó chỉ thấy texture đổi.
- `FarmMemory { dips }` sống ngoài mọi lần chuyển: `clearing()` nới bán kính cỏ bị giẫm
  quanh cửa kho, và từ `dips >= 2` bóng người (`Watcher`) đứng sẵn trong kho, mỗi lần một
  gần hơn. Đây là "nông trại nhớ bạn" ở dạng nhỏ nhất nhưng đúng bản chất.
- Bước qua: `Passing { fade, walking }`. `memory::tick` làm mờ sang đen (0.45s), đổi
  `state.kind` + `dips`, rồi mở lại (0.7s). Không có teleport, người chơi đứng yên tại chỗ.
- `memory::sense` là nơi duy nhất quyết định "có rift trong tầm": khoảng cách < 2.8m và
  `dot(forward, to) > 0.75`. Crosshair đổi màu theo đó — đó là toàn bộ UI.
- Tương tác: `E` trên bàn phím, chạm-không-kéo ở nửa phải trên điện thoại (`TouchAxes::tap`).
- Nút cảm ứng: hai vòng mờ ở hai góc dưới cùng một núm chạy theo ngón cái
  (`touch::draw_controls`). Chỉ hiện sau lần chạm đầu (`TouchAxes::seen`), nên chuột không
  thấy gì; `HARVEST_TOUCH=1` bật sẵn để soi art trên desktop.

## Nhà và vật thể

`house.rs`. Nhà nằm ở z = 12..22, hai phòng ngăn bởi vách z = 17, cửa quay quanh bản lề
(x = -1.3) nên mở/đóng bằng cách xoay pivot, không phải đổi mesh.

- **Collision**: `Colliders` giữ một `Aabb` cho mỗi khối đứng (bỏ qua sàn/trần vì
  `size.y < 1.0`). `move_with_collision` thử từng trục riêng để trượt dọc tường thay vì
  dính. Không có physics crate; đây là toàn bộ va chạm của game.
- **Tương tác**: `Focus` là component duy nhất đánh dấu thứ bấm được (`Rift`, `Photo`,
  `Door`). `memory::sense` chọn mục gần nhất trong 2.8 m và trong góc nhìn; crosshair
  đổi màu theo `Reach::focus`. Không có chữ trên màn hình.
- **Ảnh gia đình**: `TextureKind::Photo` vẽ ba người; `ctx.corruption` xoá mặt trước
  (mắt → đầu đặc → không đầu → chỉ còn vệt mờ). Cùng một generator, bốn mức ký ức.
- **Tiếng gõ**: không có audio (xem "Chưa có"). `house::knocks` bật một `PointLight`
  riêng treo trên cửa kho — ba nháy, nghỉ 1.1 s, ba nháy. Đó là thứ người chơi *thấy*.
- **Nhà đổi theo ký ức**: `apply_house` đổi độ nghiêng/độ hiện của ảnh, dịch đồ đạc
  (mỗi ký ức một vector lệch), và đóng/mở cửa (Forgotten luôn đóng; Corrupted đóng cho
  tới khi `dips >= 2` thì tự mở).

## Harvester

`harvester.rs` là state machine thứ hai, tách khỏi `horror.rs` (cái đó là scare script).
`Stalk::{Dormant, Watching, Approaching, Retreating}`; nó chỉ đi khi người chơi **không**
nhìn (góc nhìn ±35°), dừng ở 2.5 m, và lùi khi bị nhìn gần. `dips` quyết định nó có tồn
tại và đi nhanh đến đâu. Nó đi xuyên tường nhà/kho — `shortcut:` có ghi trong file.

## Horror director

`horror.rs` là state machine nhỏ: `Waiting → Darkness (2.5s) → Apparition (4s) → Settled`.
Khi vào Apparition, bóng người được đặt ở `player + forward * 4m` (clamp trong tường), đèn
chính giảm còn 0.3, rim light bật. Nó không đổi trạng thái ký ức nữa — tầng ký ức chỉ do
vết nứt quyết định.

## Đã có

| Thành phần | Trạng thái |
|---|---|
| Noise wrap + fbm | xong, có test |
| Palette + grade theo memory_age/time_of_day | xong |
| Generator: wood, grass, dirt, stone, rift, corn, harvester | xong, có test |
| Alpha trong sprite + corruption giữ alpha | xong, có test |
| Asset lab PNG (sheet + sprite) | xong |
| FPS controller, fog, đèn nhấp nháy | xong |
| Nhà kho từ mesh code, cánh đồng ngô | xong |
| Rift bằng WESL | xong |
| Một sự kiện kinh dị có trigger | xong |
| Bốn trạng thái ký ức + vòng chuyển có fade | xong, có test |
| Nông trại nhớ hành vi (cỏ giẫm, bóng người tiến gần) | xong |
| Nhà hai phòng, cửa quay, va chạm AABB | xong |
| Ảnh gia đình mất dần chi tiết theo ký ức | xong, có test |
| Ba nhịp gõ bằng đèn + cửa tự mở | xong |
| Harvester rình (chỉ đi khi bị nhìn ra chỗ khác) | xong, có test |
| Nút cảm ứng mờ cho mobile (ring + núm) | xong, có test |

## Chưa có

- Âm thanh: `bevy_audio` cần `libasound` khi build native và cộng ~2-3 MB vào wasm. Trần
  25 MiB của Cloudflare không còn chặn (wasm stream từ release, xem README), nhưng vẫn dời
  sang Phase 5 cho tới khi cắt `bevy_gltf`/`bevy_animation`. Hiện "tiếng gõ" là ánh sáng,
  không phải tiếng.
- Building/Creature generator, level layout thủ công, memory objects.
- Nhiều vết nứt / rift dẫn tới đích khác nhau: hiện chỉ một vết nứt, đi theo vòng tròn.
- Avian Physics: chưa cần, controller đang clamp trong hộp.
- Normal/roughness map sinh từ cùng scalar field.
- Lưu/nạp preset RON, multiple seeds (khu vực khác nhau của nông trại).

## Cạm bẫy đã gặp

- `AmbientLight` ở Bevy 0.20 là component trên camera; resource là `GlobalAmbientLight`.
- `RenderTarget::Image` nhận `ImageRenderTarget` (dùng `.into()` từ handle).
- `MouseMotion` đọc bằng `MessageReader`, không phải `EventReader`.
- `DirectionalLight`/`PointLight` dùng `shadow_maps_enabled`, không phải `shadows_enabled`.
- Bevy default features kéo theo `bevy_audio` (alsa) và `bevy_gilrs` (udev); cả hai không
  có trong container này nên feature list được chọn tay trong `crates/game/Cargo.toml`.
- Sprite 2D phóng to cần `ScalingMode::Fixed`, nếu không ảnh bị letterbox.
- Entity spawn với `Visibility::Hidden` rồi bật lại bằng tay rất dễ sai; thay vào đó
  park nó ngoài thế giới (y = -50) và chỉ di chuyển.
- Asset path của Bevy lấy theo `CARGO_MANIFEST_DIR` khi chạy bằng `cargo run`, nhưng lấy
  theo thư mục binary khi chạy trực tiếp → bản phát hành phải có `assets/` cạnh binary.
- Touch trên web đến dưới dạng **CSS px** còn `Window::width()` là logical (CSS /
  devicePixelRatio). Chia nửa màn hình phải dùng `physical_width()`, nếu không trên máy
  DPR 3 thì cả màn hình rơi vào nửa "nhìn" và người chơi chỉ xoay được đầu.
- Chrome sinh thêm mouse event giả cho mỗi cú chạm; nếu vừa cộng `MouseMotion` vừa cộng
  delta touch thì tốc độ xoay gấp đôi → bỏ qua mouse khi `TouchAxes::active`.
- Điện thoại dọc: canvas backing không co theo chiều dọc, game nằm trong một dải 16:9 →
  `#rotate` trong `web/index.html` che và yêu cầu xoay máy thay vì phóng méo hình.
- Camera 2D `Fixed { 1280, 720 }` kéo giãn theo cửa sổ, nên một hình tròn vẽ bằng world
  unit bị méo theo tỉ lệ màn hình; HUD cảm ứng phải đặt và đo theo pixel màn hình
  (`WINDOW / window.size`).
