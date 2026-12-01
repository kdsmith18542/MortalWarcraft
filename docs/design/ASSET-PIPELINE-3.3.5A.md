# 3.3.5a asset pipeline and engine spike

Status: feasibility confirmed; spike plan below. Applies to the decision "true 3.3.5a client first"
for Survivors of Azeroth.

## 1. Environment inventory (checked 2026-10-30)

| Item | Finding |
|---|---|
| Client | `/media/keith/Data2/whitemanefrost/FrostmourneRebuffed` |
| Build | **3.3.5a build 12340** (`Wow.exe`, `WOWCOMSATCLIENT12340`) |
| Data | 25 GB: `Data/common.MPQ` 11 GB, `rebuffed.mpq` 446 MB, `rebuffed-hd-{ch,cr,it,wo}.mpq` ~14 GB, `Data/enGB/locale-enGB.MPQ` 1.7 GB |
| Maps | present in `common.MPQ` (probe found `Azeroth.wdt`, `Azeroth_30_48.adt`, `Northrend.wdt`, `Northrend_33_24.adt`) |
| Models | present (`Character\Human\Male\HumanMale.m2`, `.skin`) in `common.MPQ` and HD overrides in `rebuffed-hd-ch.mpq` |
| DBCs | present in `rebuffed.mpq` and `locale-enGB.MPQ` (`Spell.dbc`, `ChrClasses.dbc`, `Talent.dbc`, `Item.dbc`, `Map.dbc`) |
| Interface | `Interface\FrameXML\FrameXML.toc` present in `rebuffed.mpq` |

## 2. Probe result: our current MPQ layer is insufficient, warcraft-rs works

- `benilla-mpq` (1.12 layer) opens `common.MPQ` but finds **nothing**: its header is `MPQ\x1a`,
  header size `0x2c`, format version **3** with hi-block/HET/BET-era layout; our reader assumes
  v1 offsets and 32-bit file positions. The archive is ~11 GB, so hi-block is required.
- `wow-mpq` 0.7.0 (warcraft-rs, MIT/Apache) reads it correctly: direct `find_file` resolved
  WDT/ADT/M2/skin, and `read_file("(listfile)")` returned 1.35 MB (10 MB uncompressed). The
  repack and locale archives also open, with DBCs and Interface files.
- Conclusion: **do not extend benilla-mpq**; adopt `wow-mpq` (patch chain, v1–v4) for 3.3.5a.

## 3. Format gaps between 1.12 and 3.3.5a

| Format | Current (1.12) | 3.3.5a | Work |
|---|---|---|---|
| MPQ | v1 offsets, no hi-block | v3/hi-block, LZMA | `wow-mpq` + patch chain |
| DBC | 1.12 schemas | same WDBC container, different field counts/data | `wow-dbc` typed schemas; our catalogs rebuilt from 3.3.5a |
| ADT | monolithic, MCLQ liquids | monolithic + **MH2O** water, different layers/shadows | `wow-adt`; new terrain mesh/material path |
| M2 | 1.12 version/animations | **v264+**, separate `.skin`, new bones/textures/particles | `wow-m2`; new skinned renderer path |
| WMO | v14/16 | **v17**, new shaders/lights | `wow-wmo`; new batch/material path |
| BLP | BLP2 | BLP2 (mostly same) | `wow-blp`; verify palettes/DXT |
| WDT | 1.12 | 3.3.5a tiles/global WMO | `wow-wdt`/`wow-adt` |
| UI | FrameXML 1.12 | 3.3.5a FrameXML | not needed (survivors uses its own Bevy UI) |
| Sounds | MP3/WAV via MPQ | same | path/catalog changes only |

## 4. Architecture choice

Keep the parts that are already proven and era-independent:

- Bevy app shell, UI/input, camera, gamepad, audio mixer.
- Survivors sim (classes, cards, enemies, abilities, run rules).
- Netcode (UDP snapshots, relay, chat, revive, Quick Play).
- Content-pack model (JSON/bitcode) as the class/card/gear source.

Replace the asset/data layer for the 3.3.5a client:

```
assets-335 (new crate)
  ├─ wow-mpq patch chain (common + locale + rebuff patches)
  ├─ wow-dbc typed catalogs (classes, races, spells, talents, items, maps)
  ├─ wow-adt terrain tiles + MH2O liquids
  ├─ wow-m2 skinned models + .skin + animations
  ├─ wow-wmo interiors
  ├─ wow-blp textures
  └─ warcraft-rs CLI for offline extraction/validation
```

Two implementation options after the spike:

1. **Adapter** — add a second backend behind trait objects in `benilla-world`/`benilla-assets` so
   `benilla-app` keeps one code path. Lowest app churn, highest refactor risk in tightly coupled
   render code.
2. **New client crate** — `warcraft-survivors-335` reuses `survivors::{data,cards,enemies,...}` and
   `wenilla-*`, with a new asset/world/render layer. Cleaner era boundary; some duplication.

Recommendation: spike both minimally (terrain + one skinned character in Bevy), then choose. The
content pack and sim must not depend on either choice.

## 4b. Spike log (2026-10-30 findings)

Fixtures extracted locally to `/tmp/wow335-fixtures` (not shipped):

- **DBC**: typed readers work for `ChrClasses` (10), `ChrRaces` (21), `Map` (135),
  `Talent` (893), `Item` (58067), `AreaTable` (2341). `Spell.dbc` is custom: 55,350
  records × 234 fields × 936 B, and the typed reader rejects an unknown `AuraMod=396`.
  → Need a tolerant/raw DBC reader for custom tables; the standard typed tables are fine.
- **BLP**: `INV_Misc_QuestionMark.blp` loads (64×64).
- **M2**: HD models in `rebuffed-hd-ch.mpq` are valid v264 (`MD20`, 5.8 MB, 16,001
  vertices, 228 bones, 162 animations), and `.skin` parses with 16,001 indices.
  **`wow-m2` 0.7.0 (and main) fails on every real 3.3.5a model with `UnexpectedEof`.**
  Debug tracing shows an array read at a *float* address (`0x42c80000`, count
  `0x3f800000`) after the material/particle fields: the v264 header/parse layout is
  misaligned around the later arrays (the bounding-box floats are being read as an
  array). This is a fixable parser bug, not corrupt data.
- **ADT/maps**: `common.MPQ` is an MPQ v3/hi-block archive. `wow-mpq` resolves entries
  (`Azeroth.wdt`, `Azeroth_30_48.adt`, `Northrend.wdt`, `Northrend_33_24.adt`) but the
  extracted bytes are **zero-padded then garbage**; `(listfile)` reads 4,096 zeros then
  garbage; 7-Zip cannot open the archive at all. The HD archives (`rebuffed-hd-*.mpq`)
  and rebuffed/locale DBCs are readable. → The Frostmourne repack's `common.MPQ` is
  protected/nonstandard; **do not bypass it**. A clean 3.3.5a build-12340 client is
  required for maps and base models.
- **Related project**: `wrath-rs` (`/media/keith/New Volume/BACKUP/wrath-rs`) is a
  3.3.5a **server emulator**, not a client/renderer. Its README says a stock client
  login-to-play loop is unverified and it is "nowhere near" hosting players; it is not a
  replacement for AzerothCore. Useful pieces: `wow_messages`, DBC extractor, auth/world
  architecture references.

Consequences for the plan:

1. **Content work is unblocked** (DBC content pack, class/card design, sim, UI, co-op).
2. **Terrain and base models are blocked on a clean client**; the HD model pack alone is
   not a complete asset set.
3. **M2 runtime loading needs a parser fix** (or an offline conversion pipeline). This is
   the highest-risk engine task.
4. Do not build the launcher's Survivors entry around the protected repack.

## 4c. Spike log (2026-10-31 findings, clean Warmane client)

Mesh path proven in `mortal-render-335` (Bevy) against the clean build-12340 client:

- **M2 v264 parse**: works via the vendored patched `wow-m2` minimal path
  (`HumanMale.m2`: 5,264 verts, 138 bones, 156 anims; `HumanMale00.skin`: 5,264
  lookup entries, 19,068 triangle indices).
- **Index mapping**: `.skin` triangles are indices into the *lookup table*, not the
  vertex array. Correct assembly is `vertex = lookup[triangles[i]]`. Direct indexing
  produces a scrambled ball; lookup gives sane face sizes (~0.09 vs ~0.53 avg edge).
- **Coordinate system**: WoW M2 data is Z-up. Rendering raw positions into Y-up Bevy
  lays the mesh flat and inside-out. Map `(x, y, z) -> (-y, z, -x)` for positions and
  normals; characters face `-Z` after remap, so rotate the entity 180° to face a
  default `+Z` camera.
- **No bind-pose skinning needed**: raw M2 vertex positions are already model-space
  bind pose. Running `wow-m2`'s `M2Skinner::calculate_bind_pose()` collapses the mesh
  (bbox height 2.13 -> 0.93), so skip it for static renders.
- **Culling**: enable backface culling (`Face::Back`). Two-sided rendering shows
  interior skirt/gauntlet layers as black triangles; with culling the untextured
  model is clean.
- **Textures**: body textures are replaceable (empty filename) and need
  `CharSections`; for the spike, the standard `...Skin00_00.blp` next to the model is
  a valid stand-in (`HumanMaleSkin00_00.blp`, 512×512). The Warmane `HumanMale.m2` is
  an HD replacement model (its hardcoded eyeglow points at
  `Character\BloodElf\Female\DeathKnightEyeGlow.blp`), so a stock-creature fixture
  should be used to validate parser behaviour.
- **v264 animation tracks are two-level**: per track, `timestamps`/`values` are
  arrays of per-animation arrays (up to 156 entries). `wow-m2`'s `M2TrackResolver`
  reads the outer offsets as if they were keyframes; resolve the inner
  `(count, offset)` pair for the chosen animation index instead.
- **M2CompQuat decoding**: components are *unsigned* 16-bit centered on 32767
  (`identity = 32767,32767,32767,65535`), converted as `(u16 - 32767) / 32767`.
  Reading them as `i16 / 32767` yields length-√3 garbage and explodes the mesh.
  Do not negate X.
- **M2Sequence stride**: v264 sequences are 64 bytes and include `replay` (8 B) and
  `blendTime` (4 B) before the bounding volume. Stock `wow-m2` parsed 52 bytes, so
  every sequence after the first was garbage (Walk/Run/Death missing). Vendored
  parser patched; the sequence list now decodes correctly.
- **Bone pose**: `local = T(pivot + translation) * R * S * T(-pivot)`,
  `global = parent_global * local`; at rest every global is identity, so the skin
  matrix is the global matrix itself (no inverse bind needed). Skin vertices in WoW
  space, then apply the axis remap + scene fit.
- **Verified**: Stand (id 0, 2667 ms) and Walk (id 4, 1000 ms) play at real time with
  CPU skinning of 5,264 vertices per frame. Textures/particles/attachments/lights
  beyond the body layer are still unparsed.
- **Per-batch materials**: skin batches are 1:1 with submeshes in this model. Texture
  combos resolve to: 0 Body (38 batches), 1 Environment (17, hair/eyes slot), 2 Item
  (5, armor geosets), 3 hardcoded eyeglow (1). Rendering one mesh per batch with the
  body texture for combos 0/1, additive unlit for the hardcoded eyeglow, and skipping
  combo 2 (nothing equipped) renders a clean base character with glowing eyes.
  The Environment/hair slot still needs `CharSections.dbc` resolution.


## 4e. Terrain spike (2026-10-31)

`mortal-render-335 --adt "World\Maps\Azeroth\Azeroth_30_48.adt"` renders a real
Elwynn tile in Bevy:

- 256 MCNK chunks → 256 meshes; each uses the 145-value MCVT height grid
  (9×9 outer + 8×8 inner interleaved) and 4 triangles per 8×8 cell around the
  center vertex.
- One BLP per chunk from the base MCLY layer (5 unique Elwynn/Wetlands/Westfall
  tiles), loaded via `wow-blp`.
- Normals are regenerated from geometry; vertex spacing 4.1667 yd, chunk 33.333 yd.
- **Coordinate bug**: `wow-adt`'s `McnkHeader::world_position()` reorders the raw
  `[X, Y, Z]` into `[Z, X, Y]`, which turns WoW's large world Y into height.
  Use the raw `position` field directly for 3.3.5a.
- Not yet handled: MCAL alpha-map blending (extra layers), MH2O water, MCNK spot
  holes, MMDX/MDDF doodads, MWMO/MODF WMOs. The base-layer view is coherent but
  paths/roads only appear where a chunk's base layer happens to be dirt.

## 4f. MVP integration (2026-10-31): 3.3.5a terrain in the shipping game

The fastest playable path kept the existing `benilla-*` renderer/sim/UI/net and swapped only the
terrain byte source, rather than rebuilding gameplay in the Bevy spike.

- **3.3.5a chain**: `benilla-formats/src/wotlk.rs` adds `Chain335`, a `wow-mpq`-backed mount of
  `common`, `common-2`, `expansion`, `lichking`, `patch*.MPQ`, and locale archives in patch
  priority.
- **Fallback**: `Chain` (1.12) keeps its archives and gains an optional `Mutex<Chain335>`; a file
  missing from the 1.12 chain is read from 3.3.5a. This resolves WotLK terrain textures without
  touching the gameplay DBC/model paths.
- **Asset source**: `benilla-assets` registers `mpq335://` when `$WOW_DATA_335` points at a clean
  client (client dir or its `Data` dir). `terrain_source()` picks `mpq335` for ADT/WDT when the
  source actually opened; everything else still loads from `mpq://`.
- **ADT dispatch**: `AdtLoader` checks the load path's source. `mpq335` → new
  `adt_to_tile_mesh_wotlk` (wow-adt root → `TileMesh`/`ChunkMesh`); otherwise the 1.12 parser.
- **WotLK ADT adapter**: 145-vertex MCVT lattice with lattice-snapped seams, computed continuous
  normals, four fan triangles per cell with low-res holes, MCLY layers/effect ids, MCAL alpha maps
  (8-bit and 4-bit RLE), MCSH shadow bits, `area_id`, impassable flag. MH2O layers build the same
  `LiquidMesh` as MCLQ (per-layer exists bitmaps, LVF 0–3 heights/UV/depth, LiquidType 1–4), and
  doodads/WMOs stream through the v264 M2/WMO loaders. In-world character bodies bind the v264
  rig (skeleton, gait clips, 3.3.5a textures) when the 3.3.5a source registers, so the Survivors
  hero renders on the era's model; glue and dressing-room previews stay on 1.12.
- **Gotcha**: wow-adt's `predTex`/`noEffectDoodad` packing does not match the 64-cell layout, and
  decoding it as `u8 >> (2*col)` panics. Those grids only drive clutter selection, so they are
  left defaulted for now.
- **Result**: the shipping `warcraft-survivors` binary starts a normal run on 3.3.5a Barrens and
  Elwynn tiles (WotLK textures, alpha-blended paths, rolling terrain) with the existing HUD,
  enemies, combat numbers, minimap, saves, and co-op code unchanged. `$WOW_DATA_335` is optional:
  without it the game is byte-identical to the 1.12 build.
- **Next for completeness**: animated 3.3.5a creatures; animated character bodies are bound
  in-world (the S3 hero bind), with visual verification still to run.

## 5. Spike plan (gates, time-agnostic)

### S0 — reader (done)
- `wow-mpq` opens all 3.3.5a archives; direct paths resolve; listfile readable.
- Exit: a CLI can extract `Azeroth.wdt`, one ADT, one M2/skin, one BLP, and the five DBCs.

### S1 — DBC content pack
- Use `wow-dbc` (or typed readers) for: `ChrClasses`, `ChrRaces`, `Spell`, `SpellVisual`,
  `SpellVisualKit`, `Talent`, `TalentTab`, `Item`, `ItemDisplayInfo`, `Map`, `AreaTable`,
  `LoadingScreens`, `Light`.
- Generate `content-pack-335.json`: classes, specs, resources, signature spells, talent rows,
  candidate card abilities (with school, cooldown, range, coefficients), gear slots/sets.
- Exit: 10 classes and 30 specs visible from data; a card pool can be generated for one class.

### S2 — terrain
- Parse one 3.3.5a ADT (Elwynn `Azeroth_30_48` or Northrend) with `wow-adt`.
- Build Bevy mesh: MCVT/MCNR/MCLY normals/uvs, MH2O water, MTEX textures via `wow-blp`, MDDF
  doodads (M2) and MODF WMOs.
- Exit: one tile renders with correct materials at 1080p, camera orbit, 60 fps target.

### S3 — character
- Parse `HumanMale.m2` + `.skin` with `wow-m2`; skeleton, attachments, animations (idle/run/attack),
  textures via BLP.
- Bind to the existing survivors hero controller.
- Exit: a Human Warrior walks, attacks, and casts one spell visual on the tile.

### S4 — spell visuals
- Map `SpellVisual`/`SpellVisualKit`/`SpellVisualEffectName` to M2/particle/sound assets.
- Start with one bolt/one nova; verify layered effects.
- Exit: one class's starter ability looks correct in-game.

### S5 — arena loop
- Load a full battleground map (Gurubashi or Elwynn slice), spawn waves from the existing sim,
  HUD, cards, results.
- Exit: 5-minute run, no asset errors, memory/frame budget recorded.

### S6 — decision gate
- Compare adapter vs new crate on: code churn, boot time, memory, frame time, asset coverage.
- Lock the client architecture; then proceed to the P1 foundation and content build.

## 6. Risks

- **warcraft-rs maturity** is the main dependency (one maintainer, nights-and-weekends). Mitigate:
  pin versions, vendor the crates we depend on, test against both this repack and a clean 3.3.5a
  client, keep format fixtures.
- **M2 v264 animation/skinning** is the hardest visual piece; if the crate is incomplete, budget
  for a focused parser/renderer fix or fall back to static models for the first milestone.
- **WMO interiors** (Naxxramas, Scarlet Monastery) are a separate path from ADT terrain; do not
  block the outdoor spike on them.
- **HD repack overrides**: `rebuffed-hd-*.mpq` may shadow base files; use a patch chain in the same
  order as the client, and keep a clean-client fixture for regression.
- **Legal**: client data stays on the user's machine; we never ship MPQs or extracted assets.
  Launcher downloads only our own patches/addons and requires a user-owned 3.3.5a client.

## 7. Launcher evolution (current state → Mortal Eco Launcher)

Current `MortalWarcraft/launcher` is WotLK-only: client path, integrity, DBC patching, addon
install, realmlist, Dashboard/Settings/Logs/About. It is **not** multi-game yet.

Target catalog:

```
Mortal Eco Launcher
  ├─ Account (one-tap profile / device flow)
  ├─ Games: Mortal Warcraft realm (3.3.5a), Survivors of Azeroth (3.3.5a client)
  ├─ Per-game: install path, manifest, patch chain, update channel, launch args
  ├─ Shared: news, friends/presence, points balance, support, logs
  └─ Policy: never download Blizzard client data; verify user-owned client; ship only our patches
```

Launcher work is P1 and can proceed in parallel with the asset spike; it does not block S1–S4.

## 8. Immediate next actions

1. Extract fixtures: `Azeroth.wdt`, `Azeroth_30_48.adt`, `HumanMale.m2/.skin`, one BLP, and the
   five DBCs into `research/fixtures/` (not shipped).
2. Build a `assets-335` probe crate: DBC dump + ADT mesh + M2 load, headless where possible.
3. Stand up the S2 Bevy terrain render; screenshot Elwynn/Northrend tile.
4. Run S3 character render; record frame time/memory.
5. Decide adapter vs new crate at S6; update `MORTAL-SURVIVORS-PLAN.md` to v0.3.
