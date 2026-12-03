# Mortal Warcraft — Live Verification List

Status: 2026-11-02 — sections 1-2 verified in-client.
Applied: armor masteries + stat clamp, mastery passives, persistent hunger,
vanilla Interrupt reskin, 32 Mortal skills, custom skill sources (MortalUI 1.1.8).

Use this as the fast pass after each build. Mark ✅ / ❌ and note the build
date. Server logs: `docker exec mw-ac-run tail -50 /tmp/world13.log`.
Character DB: `docker exec -e MYSQL_PWD="$PW" mw-mysql mysql -uroot acore_characters`.

## 0. Preconditions

- [ ] Launcher shows **MortalUI 1.1.1** (Patch client)
- [ ] `Data/enUS/realmlist.wtf` = `set realmlist 127.0.0.1`
- [ ] Realm up: auth 3724 + world 8085 listening
- [ ] `Errors.log` is 0 bytes after login
- [ ] Login character: Haldanyr (or a fresh level 1)

## 1. Stat engine (spec 84)

Expected for Haldanyr: STR 5, AGI 3, STA 7, INT 5, SPI 2.

| Check | Expected | Where |
|---|---|---|
| [ ] Character sheet stats | Match DB `character_mortal_attributes` | C → Mortal tab |
| [ ] Max HP | `50 + STA*10` + gear HP (≈120) | C → Mortal tab |
| [ ] Max Mana | `100 + INT*10` + gear (≈150) | C → Mortal tab |
| [ ] Melee AP | `2*STR + 0.5*AGI + weaponSkill/5` (≈13) | C → Mortal tab |
| [ ] Ranged AP | `2*AGI + 0.5*STR + weaponSkill/5` | C → Mortal tab |
| [ ] Spell power | `2*INT + 0.5*SPI + bestMagic/5` (≈11) | Spell tooltip |
| [ ] Spend 1 attr point | HP/AP/SP change immediately | C → Mortal `+` |
| [ ] Mana regen (staged, needs restart) | ~`2 + SPI*0.1`/s, ×0.3 while casting | Watch mana bar |
| [ ] Gear swap | Stats change but Mortal base stays | Equip/unequip |
| [ ] Gear overflow | No stat above 150; total never above 400 | C → Mortal |
| [ ] Armor masteries | Cloth/Leather/Mail/Plate seeded for your class | C → Mortal |
| [ ] Armor mitigation | Wearing the matching armor type reduces melee damage up to 20% | Health |
| [ ] `.mw stats` | Prints STR/AGI/STA/INT/SPI + HP/Mana/AP/SP | Chat |

## 2. Skills

| Check | Expected | Where |
|---|---|---|
| [ ] Kill with 2H mace | Mortal **Maces** +, Swords unchanged | C → Mortal skills |
| [ ] Kill with staff/dagger | **Spears/Swords** + | C → Mortal skills |
| [ ] Kill with gun/bow | **Crossbows/Bows** + | C → Mortal skills |
| [ ] Take melee damage | **Defense** + (max once per 2s) | C → Mortal skills |
| [ ] Cast Fireball/Frostbolt | **Fire/Frost** + | C → Mortal skills |
| [ ] Login message | "Gathering kit granted..." once | Chat |
| [ ] Inventory | Mining Pick, Skinning Knife, Fishing Pole | Bags |
| [ ] Spellbook | Mining, Herbalism, Skinning, Fishing + tracking | Spellbook |
| [ ] Mine a node | **Mining** + (mirrors vanilla) | C → Mortal skills |
| [ ] Pick an herb | **Herbalism** + | C → Mortal skills |
| [ ] Skin a corpse | **Skinning** + | C → Mortal skills |
| [ ] Catch a fish | **Fishing** + | C → Mortal skills |
| [ ] Craft BS/LW/Alchemy item | **Blacksmithing/Leatherworking/Alchemy** + | C → Mortal skills |
| [ ] Gather any node | **Material Lore** + | C → Mortal skills |
| [ ] Kill a humanoid | **Pickpocket** + | C → Mortal skills |
| [ ] Loot an item | **Encumbrance** + (max once per 2s) | C → Mortal skills |
| [ ] Mount up | **Riding** + | C → Mortal skills |
| [ ] Vanilla weapon/defense | Pinned at max, no longer climbing | Vanilla skills (hidden) |
| [ ] `.mw status` | Shows skills + pool + mastery | Chat |

## 2b. Core Combat Kit

| Check | Expected | Where |
|---|---|---|
| [ ] Spellbook | "Mortal Interrupt" (reskinned name/description) | Spellbook |
| [ ] Spell tooltip | 30 yd, 10s cooldown, 3s lockout | Spellbook |
| [ ] Client patch | `Data/patch-M.MPQ` installed (≈4.9 MB) | Client folder |
| [x] Custom Spell.dbc rows | `GetSpellInfo(90010)` → "Brace"; `90020` → "Hunger: Peckish"; `900100` → "Rift Participant" (verified 2026-11-30 in the warmane client via patched patch-M.MPQ) | Chat `/run` |
| [ ] Target casting + Shift-I | Cast stops, 3s lockout, 10s CD | Target cast bar |
| [ ] Kit button | Same as Shift-I | Mortal Kit bar |
| [ ] `/interrupt` | Works out of combat; secure button in combat | Chat |
| [ ] `/kit` | Toggles the kit bar | Chat |
| [ ] Brace | Gone from commands, UI and server | Chat/UI |

**Survival auras (client-verified 2026-11-30 on the local realm):**

| Check | Expected | Where |
|---|---|---|
| [x] Hunger aura | `.mw hunger 5` → `UnitAura` lists "Hunger: Emaciated" 90024; all stats drop (5/3/7/5/2 → 3/1/4/3/1); `.mw hunger 100` removes it | Chat `/run` |
| [x] Encumbrance aura | weight 100/115 → "Encumbered: Medium" 90031 (−15% speed); tier tracks weight/max | Chat + Weight UI |
| [x] Crime aura | seeded 45s criminal flag → "Criminal" 90040 applied on login; expiry prints "Criminal flag removed.", deletes the DB row and drops 90040 | Chat + DB |

## 2c. HUD overlays and map layers (verified 2026-11-30, local realm)

| Check | Result |
|---|---|
| Hunger bar | PASS — bar now sits below `PlayerFrame` (above it was off-screen in a windowed client); updates with the HUNGER packet and turns yellow/red by tier |
| Weight display | PASS — `Weight: 100/125` above the backpack; red backdrop when overloaded |
| Mortal character tab | PASS — tab 5 "Mortal" opens Mortal Skills & Stats with live level/attributes/hunger/weight/temperature/notoriety |
| Mastery window | PASS — `N` opens Mortal Mastery (Earned 2 / Available 1) |
| Minimap risk ring | PASS — yellow ring in Badlands (risk 1), hidden in Azuremyst (risk 0); centered ring asset, not the border atlas |
| Zone signage | PASS — "MID-RISK ZONE / Entering: Badlands" with loot rules; zone name resolved from the numeric server field |
| Risk banner | PASS — shows once per transition and is suppressed when the detailed signage is present (no more 2s re-show/toast spam) |
| Crime/status panel | PASS for data path; only appears while notoriety/flag/bounty > 0 |
| World-map POI pins | PASS (live 2026-12-02) — 4 POIs sent; Stormwind map shows the auction-house coin and inn fork/knife pins in the Trade District; `/mwpin` renders test pins; see §11 |

## 10. Release 1.2.2 / patch-M-1.1.0 (published 2026-12-01)

- Live manifest `downloads/mmo/latest.json` flipped 1.1.9 → 1.2.2
  (MortalUI 1.2.1→1.2.2, patch-M-1.0.4 → patch-M-1.1.0). Previous manifest
  kept at `/tmp/latest.json.1.1.9-backup` on the dedi; flip back by copying
  it over latest.json if a rollback is ever needed.
- Verified end to end against the LIVE manifest with the launcher's own
  `--mmo-patch-install`: 73 files, `patch current` afterwards, installed
  `patch-M.MPQ` sha matches, extracted Spell.dbc has 49856 rows with 17/17
  customs, 32747 at 10s CD / 30 yd, 90024 as all-stats −35%.
- World-map POI pins: server feed, coordinates, packet path and on-client render
  verified live 2026-12-02 (see §11): `sent 4 map pins`, Stormwind shows the
  auction coin + inn fork/knife pins; client stable.

## 11. Mortal module + world-map pins live (verified 2026-12-02)

- The live worldserver had been running a **dynamic** mod-mortal `.so` that the
  binary never loaded (no module loader linked; `worldserver` Nov 14). Server-side
  Mortal systems (hunger, `.mw` commands, POIs, auras) were therefore absent even
  though the client addon was installed. Rebuilt `worldserver` with
  `-DMODULES=static` (scripts stay dynamic) and redeployed; boot now logs the
  `mod-mortal: ... loaded` systems and `.mw pins` answers
  `Map POIs loaded: 4. Pins re-sent for zone 1519.`
- `MortalMapPois::SendPins` called `Map2ZoneCoordinates(x, y, poi.wmaId)`, but
  `sWorldMapAreaStore` is keyed by **area_id** (`WorldMapAreaEntry::area_id`, the
  `n` field), not the DBC record id. Passing `wmaId` (301) made the lookup fail and
  every pin log `no map bounds`. Fixed to `poi.zoneId` (1519/1637); all 4 POIs
  convert inside 0..100 and are sent.
- Addon transport: sending the payload with `CHAT_MSG_ADDON` crashed the 3.3.5a
  client at world load (ERROR #134, reproduced with the addon disabled). Sending a
  `CHAT_MSG_WHISPER` with `LANG_ADDON` is stable and the client still dispatches it
  as an addon message; MortalUI 1.2.2 renders the pins. Do not switch back to
  `CHAT_MSG_ADDON` without a Windows-client crash test.
- Visual: Stormwind world map shows the auction-house coin and inn fork/knife pins
  in the Trade District; `sent 4 map pins to Pincheck` in Server.log.
- Client release 1.2.4 (addon 1.2.4 + patch-M-1.1.0) is live and stable. 1.2.3
  removed the broken embedded HandyNotes load (the minimal LibStub returns a
  version number, so indexing it as a library errored). 1.2.4 fixed the
  build-preset dropdown: `UIDropDownMenu_SetWidth` concatenates
  `frame:GetName().."Middle"`, so the nameless `UIDropDownMenuTemplate` frame
  errored at Blizzard `UIDropDownMenu.lua:836`; it now has the global name
  `MortalUIBuildPresetType`. Launcher path verified: `1.2.3 installed · 1.2.4
  available` → `installed 73 files (MortalUI 1.2.4)` → `1.2.4 installed · patch
  current`; the 1.2.4 client loads in world with no new FrameXML error. Previous
  manifests are kept under `/tmp` on the dedi.

## 3. Mastery

| Check | Expected | Where |
|---|---|---|
| [ ] `N` / `/mastery` / `/mortal` / tab button | Mastery window opens | UI |
| [ ] Below 50 skill points | `Available: 0`, Invest disabled | Mastery window |
| [ ] At 50 skill points | `Available: 1` | Mastery window |
| [ ] Invest Warlord | +2 STR, Warlord count +1, available −1 | C → Mortal + DB |
| [ ] Relog | Investment persists | DB `character_mortal_progress` |
| [ ] Warlord passive | +1% melee damage per invested point | Damage numbers |
| [ ] Guardian passive | -1% melee damage taken per invested point | Damage taken |
| [ ] Explorer passive | +0.5% dodge per invested point | Dodge/combat log |
| [ ] `.mw mastery respec` | Points refunded, gifts removed, available restored | Chat + C |
| [ ] Vanilla talent frame | Never opens; 0 talent points at level 10+ | N / talents button |

## 3b. Hunger

| Check | Expected | Where |
|---|---|---|
| [ ] Hunger bar | Starts at 100 and ticks down 1/min | UI |
| [ ] `.mw hunger 5` | Sets hunger to 5 (GM) | Chat + bar |
| [ ] Wait 1 min | Hunger 5 → 4 | UI |
| [ ] Eat food | Hunger +20 | UI |
| [ ] `.mw hunger 0` + wait | Starvation damage + message | Health/chat |
| [ ] Relog | Hunger persists | DB `character_mortal_survival` |

## 4. Starter package

| Check | Expected | Where |
|---|---|---|
| [ ] Fresh character | Welcome messages (no trainers/talents) | Chat |
| [ ] Fresh character | 10 unspent points, two seeded skills | C → Mortal |
| [ ] Existing Haldanyr | Starter not re-applied | DB `starter_applied=1` |
| [ ] Fresh character spellbook | Gathering spells only, no class starters | Spellbook / server log ("starts with N spells") |
| [ ] New character class spells | Stripped once at starter; gathering/tracking remain | Spellbook / log |
| [ ] `.mw strip` | Removes vanilla class spells on demand | Spellbook |
| [ ] Existing characters | Spells are never auto-removed after starter | Relog |
| [ ] Fishing achievement | One-time onboarding pop on first grant | Achievement toast |
| [ ] DK character | Starter applied (known gap: no Ebon Hold/runes) | Chat |

## 5. Zones / risk

| Check | Expected | Where |
|---|---|---|
| [ ] Elwynn / Azuremyst | `[Safe Zone]` | Zone banner |
| [ ] Westfall | `[Medium Risk]` | Zone banner |
| [ ] Stranglethorn Vale | `[FULL LOOT ZONE]` + PvP flag | Banner + portrait |
| [ ] Outland/Northrend zone | Not Green (Yellow/Red) | Banner |
| [ ] Unknown/test zone | Green (documented fallback) | Banner |

## 6. Talents / RDF / vanilla systems

| Check | Expected | Where |
|---|---|---|
| [ ] `Rate.Talent=0` + hook | 0 points even after `.levelup 10` | Talent frame |
| [ ] RDF disabled | Queue unavailable/rejected | Dungeon Finder |
| [ ] XP | No vanilla XP gain | XP bar |
| [ ] Vanilla skill gain | Weapon/defense frozen at max | Skills |

## 7. Commands

- [ ] `.mw status` — summary
- [ ] `.mw attr str 1` — spends 1 point
- [ ] `.mw attr sta 5` — shift-click equivalent
- [ ] `.mw mastery spend warlord` — refuses at 0, works at 50+
- [ ] `.mw mastery respec` — refunds invested points
- [ ] `.mw attr str 999` — refuses over caps

## 8. Launcher / patch

- [ ] Patch client → 1.1.1, realmlist stays `127.0.0.1`
- [ ] Check shows installed, no DBC patch
- [ ] Launch MMO uses the configured realmlist
- [ ] Addon folder has `ui_mastery.lua`
- [ ] `--self-check` reports up-to-date or available against the launcher manifest
- [ ] `--self-update` swaps the running launcher transactionally (`.bak` kept, no
      `.new`/`.old` residue, replaced binary executes) — see `/tmp` selftest pattern;
      new version applies on next start

## 9. Known not-yet-wired (do not fail the pass)

- Shrine +5/s bonus and resting 1.5x multiplier
- Lumberjacking/Carpentry gain sources (need custom trees/recipes); armor encumbrance-penalty reduction and real weight (item weight is not loaded in this core); temperature/influence/stronghold
- Interrupt 32747 reskin is staged, not published: "Mortal Interrupt", the 3s-lockout
  description, 30 yd range and 10s cooldown are in `dist/Spell.dbc` plus
  `SPELL_OVERRIDES_MORTAL.csv`, and in the staged `patch-M-1.1.0.MPQ` + MortalUI 1.2.1.
  The live server's `Spell.dbc` and the published patch-M-1.0.4 are still stock
  ("Interrupt", 100 yd, no cooldown), so ship the server DBC and client MPQ together.
  The local server DBC now carries the reskin, so §2b can be exercised locally.
- Level-up broadcast fix (proper `PSendSysMessage` args), the survival aura wiring and
  MortalUI 1.2.2 are now live with the static mod-mortal build (§11); verified in-client.
  The live module also logs "Pincheck level up you to (1)" on login.
- Custom 900xx spells are wired for hunger (90020–90025), encumbrance (90030–90034)
  and crime (90040) as of 2026-11-30. Brace 90010, Rift 900100 and tracking
  90050–90052 are defined but still unused (Brace is deprecated by the current kit)
- World-map POI pins are implemented and live (§11); the world-map **risk tint** is
  still not implemented. The minimap risk ring and zone signage are working map
  layers.
- 14 legacy root files (`MortalUI_StatsOverlay.lua`, `MortalUI_MapPins.lua`, …) and
  `MortalUI.xml` are **not loaded** — they need Ace3/AIO and retail APIs. Edit
  `modules/*.lua` only; `embeds.xml` is the load list.
- Nameplates, tooltip injector and faction standing are inert: no `NAMEPLATE`/`TOOLTIP`
  packets are sent, and `ui_faction_standing.lua` needs AIO, which is not embedded.
- The stats page Haste row always shows "-" (`GetHaste` does not exist in 3.3.5a).
- Mortal attribute overflow normalization from gear
- Mastery respec
- Temperature / influence / stronghold systems
