# Mortal Warcraft patch: wow-m2 0.7.0 (Wrath v264)

This is a vendored copy of `wow-m2` 0.7.0 (MIT OR Apache-2.0). The only changes are in
`src/model.rs`:

- For version >= 264 (Wrath), the parser skips particle/ribbon emitters and the later
  optional sections (texture/color/transparency animations, events, attachments, cameras,
  lights). 0.7.0 reads their v264 track/attachment layouts incorrectly and hits EOF.
- Header, vertices, bones, animations, textures, materials, BLP and `.skin` still load.

This is a **geometry milestone** patch, not a complete v264 implementation. Remove it as the
upstream layouts are implemented. Verified against real 3.3.5a models:

- `Interface\Glues\Models\ui_human\ui_human.m2`: 1,244 vertices, 61 bones, 1 animation.
- HD `HumanMale.m2`: 16,001 vertices, 228 bones, 162 animations.
- HD `BloodElfMale.m2`: 19,327 vertices, 260 bones, 158 animations.
- `.skin` files parse (HumanMale: 16,001 indices).
