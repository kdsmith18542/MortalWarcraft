# Vanilla 3.3.5a Feature Coverage Audit

**Status:** research complete 2026-11-02
**Scope:** verify that every vanilla 3.3.5a class, skill, zone, and system has
an explicit Mortal decision (keep / redesign / remove), and record the gaps.

## 1. Method

- Enumerated the client's own DBCs from `azerothcore/env/dist/data/dbc/`
  (`ChrClasses`, `TalentTab`, `SkillLine`, `Map`, `AreaTable`), so counts are
  the build the server actually runs, not a wiki approximation.
- Cross-checked every system keyword against `docs/specs/` and `docs/design/`.
- Used the Warcraft Wiki WotLK page to confirm the expansion feature set
  (Northrend, death knight, inscription/glyphs, achievements, Wintergrasp,
  vehicles, phasing, RDF in 3.3, dual spec).

## 2. Classes

`ChrClasses.dbc` contains **10 classes** (9 vanilla + death knight).

| Class | Starter package | Class mechanics (stances/forms/totems/pets/runes) |
|---|---|---|
| Warrior | ✅ `MortalStarter.cpp` | Not mapped — no stance policy |
| Paladin | ✅ | Not mapped — auras/seals |
| Hunter | ✅ | Pet system partially reused by `90-mortal-living-assets-companions.md` (mounts/companions), not hunter combat pets |
| Rogue | ✅ | Stealth exists as a Mortal skill; poisons not mapped |
| Priest | ✅ | Not mapped |
| Death Knight | ✅ (treated as a normal starter) | **Gap:** runes/runeforging/Ebon Hold/level-55 start have no Mortal policy |
| Shaman | ✅ | Totems appear as spell examples in `64`, no totem system policy |
| Mage | ✅ | Portals/teleports handled by `66` |
| Warlock | ✅ | Demons only via companion spec, not combat pets |
| Druid | ✅ | **Gap:** shapeshift forms have no policy |

Verdict: all ten classes are reachable and seeded, but **class-specific
mechanics are only partially decided**. That is acceptable for a classless
design only if the answer is "removed"; the docs should say so explicitly.

### Starting spells

Design intent: **new characters start with no vanilla class spells and no
permanent racials**. Racials are replaced by Backgrounds (starting skills and
flavor perks, `66` §3.2); the class pick is flavor only. The only spells a new
character should hold are:

- Gathering baseline granted by `MortalGathering`: Mining (2575), Herb
  Gathering (2366), Skinning (8613), Fishing (7620), Smelting (2656),
  Find Minerals (2580), Find Herbs (2383), Find Fish (43308).
- Vanilla racials until Backgrounds land (currently none survive creation,
  which matches the end state).

The starter logs each new character's spellbook size at creation so silent
regressions are visible in the startup log.

`MortalGathering::EnforceClasslessSpells` removes vanilla class abilities —
spells whose SkillLine category is CLASS (7) — while keeping the gathering
baseline, Lockpicking, Mounts/Companions, racials, proficiencies and languages.
It runs once, in `MortalStarter::ApplyStarter`, so existing characters are
never stripped after the fact; `.mw strip` runs it on demand. The fishing achievement toast on first grant is a harmless one-time
onboarding pop.

## 3. Talent Tabs

`TalentTab.dbc`: **33 tabs = 30 class tabs + 3 pet trees**
(Tenacity / Ferocity / Cunning). All 30 class tabs are replaced by the three
Mortal mastery trees (Warlord / Guardian / Explorer). Pet talent trees are
irrelevant unless hunter combat pets return. No DBC patch is used; see
`15-ui-client.md` §12.1.

## 4. Skills

Vanilla `SkillLine.dbc`: **150 lines** across weapon (18), class (75),
armor (5), secondary/racial/mount (24), language (14), profession (11),
generic (1), plus 2 special rows.

Spec `01-progression.md` defines **27 Mortal skills**:

- Combat (12): Swords, Axes, Maces, Spears, Bows, Crossbows, Defense,
  Blocking, Parrying, Arcane, Fire, Frost, Shadow.
- Gathering (5): Mining, Herbalism, Lumberjacking, Skinning, Fishing.
- Crafting (5): Blacksmithing, Leatherworking, Alchemy, Carpentry,
  Material Lore.
- Utility (5): Stealth, Lockpicking, Pickpocket, Riding,
  Encumbrance Training.

Implementation `MortalCombatSkills.h` now registers **28** (2026-11-02):
all spec skills plus Material Lore as a single skill. Gathering and
Blacksmithing/Leatherworking/Alchemy gains are mirrored from the vanilla
skill events; Lumberjacking, Carpentry, Material Lore, Pickpocket, Riding,
and Encumbrance still have no gain source.
- ~~**Weapon mapping bug:** `OnCombatKill` maps only sword/axe/mace/polearm/
  bow/crossbow; daggers, staves, fist weapons, guns, thrown, and wands all
  fall through to `MORTAL_SKILL_SWORDS`.~~ **Fixed 2026-11-02.** Collapse
  rules now implemented:

  | Vanilla subclass | Mortal skill |
  |---|---|
  | Sword, Sword 2H, Dagger, Fist | Swords |
  | Axe, Axe 2H | Axes |
  | Mace, Mace 2H | Maces |
  | Polearm, Spear, Staff | Spears |
  | Bow, Thrown | Bows |
  | Crossbow, Gun | Crossbows |
  | Wand, fishing pole, misc, unarmed | no weapon skill (casters gain magic skill from casting) |

- Magic skill gain is now wired: `MortalHooks::OnSpellCast` maps the spell
  school to Arcane/Fire/Frost/Shadow and skips passive spells. Previously
  `OnSpellCastSuccess` existed but was never called, so caster skills could
  not grow.
- Armor masteries (cloth/leather/mail/plate) are specified in `84` but are
  not Mortal skills; the client's armor proficiency lines are untouched.

## 5. Zones

`Map.dbc`: **135 maps** — 47 world (includes transports/test maps),
53 dungeon, 24 raid, 6 battleground, 5 arena.
`AreaTable.dbc`: 2,307 areas, 220 top-level areas.

`03-risk-zones.md` §5 claims a "complete zone risk tier mapping" and listed
**60 zones** before this audit. The 10 missing zones were added on 2026-11-02
(proposed tiers below):

| Missing zone | Area ID | Proposed tier |
|---|---|---|
| Tirisfal Glades | 85 | Green (starting) |
| Silverpine Forest | 130 | Yellow |
| Alterac Mountains | 36 | Yellow |
| Undercity | 1497 | Green (capital) |
| Silvermoon City | 3487 | Green (capital) |
| The Exodar | 3557 | Green (capital) |
| Azuremyst Isle | 3524 | Green (starting) |
| Bloodmyst Isle | 3525 | Yellow |
| Isle of Quel'Danas | 4080 | Yellow / Red pocket |
| Hrothgar's Landing | 4742 | Yellow |

### Runtime data (fixed 2026-11-02)

`acore_world.zones_risk_flags` previously had only **17 rows** and several
were wrong. It now holds **71 rows** generated from the `03` tables above
(backup: `/tmp/opencode/zones_risk_flags.backup.sql`). Historical problems,
kept here for the record:

| Row | Actual area | Stored description | Problem |
|---|---|---|---|
| 490 | Un'Goro Crater | "Alterac Valley - Full Loot" | wrong zone (AV is map 30) |
| 1519 | Stormwind City | "STV Arena - Mid Risk" | wrong zone |
| 1977 | Zul'Gurub | "Zul'Gurub - Full Loot" | instance, not a world zone |
| 45 | Arathi Highlands | Red | doc says Yellow |
| 47 | Hillsbrad Foothills | Red | doc says Yellow |
| 139 | Tanaris | Red | doc says Yellow |

Additionally:

- **No Outland or Northrend rows at all.** `GetRiskTier()` defaults unknown
  zones to **Green**, so all of Outland/Northrend currently run as safe
  zones. `IsAllowedZone()` returns false for them, but nothing in the module
  calls it on zone entry, so the default wins.
- Starting zones/capitals present in the DB: Kalimdor (1), EK (3), Durotar,
  Tirisfal, Dun Morogh, Elwynn — but the parent-continent rows 1/3 make
  every child area fall back to Green.

This was a **P0 gameplay mismatch** with the design doc. Fixed by loading the
full `03` mapping (including Outland/Northrend) into `zones_risk_flags` and
deleting the mislabeled rows. Worldserver now logs
`Loaded 71 zone risk mappings`. Unknown areas still default to Green, so new
zones must be added to both `03` and the table.

## 6. Instances, Battlegrounds, Arenas

| Type | Count | Mortal decision |
|---|---|---|
| Dungeons | 53 | Remapped into M-T1…M-T4 tiers (`33`) |
| Raids | 24 | Remapped; 10/25 not reachable at max level 25 |
| Battlegrounds | 6 (AV, WSG, AB, EotS, Strand, IoC) | Warfronts, physical entry (`18`, `92`, `95`) |
| Arenas | 5 (Nagrand, Blade's Edge, Ruins of Lordaeron, Dalaran Sewers, Ring of Valor) | Infrastructure reused by `34` |

At max derived level 25, heroic dungeons (80), raids, arena (80), and
Wintergrasp (77) are unreachable by vanilla gates. This is intentional but
should be stated wherever instance rewards are designed.

## 7. System Coverage Matrix

Status: **Spec** = design exists; **Impl** = server/addon code exists;
**Gap** = no explicit decision found.

| Vanilla system | Status | Notes |
|---|---|---|
| Character panel | Spec + Impl | Armory tab + Mortal tab |
| Spellbook | Spec | Ability library `64`; client spellbook untouched |
| Talents | Impl | Mastery replaces; 0 talent points |
| Glyphs | Spec (converted) | Glyphs → runes (`05`); vanilla glyph UI unreachable |
| Inscription | Spec (converted) | Runecrafting (`05`) |
| Jewelcrafting | Spec | Gems/sockets in `75`; profession detail thin |
| Enchanting | Spec (converted) | Runecrafting (`05`) |
| Engineering/Tailoring/BS/LW/Alchemy | Spec | `05`; not yet Mortal skills in code |
| Cooking/Fishing/First Aid | Spec | `05`, `64` core kit |
| Archaeology | N/A | Not in 3.3.5 |
| Reforging | N/A | Not in 3.3.5 |
| Trainers | Spec (removed) | Skills grow by use; trainers become flavor |
| Talent respec | Gap | Mentor respec in `01`, no mastery respec implemented |
| Dual spec | Spec (replaced) | Loadouts `55`, `66` §4.2 |
| PvP panel / honor / arena points | Spec | `11`, `34` |
| Battlegrounds | Spec | Warfronts `18`, `92`, `95` |
| Wintergrasp | Spec | Mortal siege `95` |
| Arenas | Spec | `34` |
| Outdoor PvP objectives (Halaa, towers) | Gap | Only Wintergrasp adaptation found |
| World bosses | Spec (partial) | Risk zones mention Kazzak/Azuregos/Doomwalker; no loot/event policy |
| Dungeon/raid lockouts | Spec | `65`, `33` |
| RDF / LFG | Spec (replaced) | Non-teleporting boards `18`; no deserter/vote-kick policy |
| Achievements | Spec | `36` |
| Statistics panel | Gap | Only mentioned in capabilities analysis |
| Calendar / world events | Spec | `66` §7.1, `43` |
| Guild / guild bank | Spec | `08`; guild bank policy thin |
| Friends / social / ignore | Spec | `09`, `38` |
| Mail | Spec | `04`, `12`; COD/reagents unclear |
| Auction house | Spec | `04`, `37`, `108` |
| Bank / regional bank | Spec + Impl | `RegionalBank.cpp` |
| Bags / encumbrance | Spec + Impl (display) | Weight bar is display-only |
| Stable / hunter pets | Spec (partial) | Mount/companion reuse `90`; hunter combat pets undecided |
| Pet talents (3 trees) | Gap | Tied to hunter pets |
| Barber shop | Spec | `66` §3.1 |
| Mounts / riding | Spec | `28`; only level-20 ground mount reachable |
| Vehicles | Spec | Siege/warfront use; quest vehicles not mapped |
| Phasing | Spec (implicit) | Used by zone content; no policy doc |
| Taxi / flight paths | Spec | `66` |
| Hearthstone → Shrine Mark | Spec | `66` §2.1 |
| Summoning / meeting stones | Spec | `66` |
| Portals / teleports | Spec | `64`, `66` |
| Death / corpse run / durability | Spec | `02`, `03`, gear specs |
| Chat / channels / combat log | Spec (chat) | `85`; **combat log has no policy** |
| Macros / keybinds | Spec (client) | `39`, `40`; no Mortal restrictions |
| AddOns | Spec | `101` |
| Heirlooms | Spec | Converted to transmog `19` §3.7 |
| Titles | Spec | `36` |
| Mount/pet collections | Spec | `90`, `28` |
| Daily/weekly quests | Spec | Task board `76` §repeatables |
| Rested XP / XP curve | Removed | XP zeroed server-side |
| Race selection / racials | Spec | `66` §3.2 |
| Languages | N/A | Cosmetic, no policy needed |
| Death knight runes/runeforging | Gap | See §2 |
| Druid forms / warrior stances / auras | Gap | See §2 |
| Ammo / reagents | Gap | No explicit removal/rework policy |

## 8. Prioritized Gaps

**P0 — breaks the intended experience now**

1. ~~`zones_risk_flags` incomplete/wrong.~~ **Fixed 2026-11-02** (71 rows).
2. ~~Weapon-skill mapping fallthrough.~~ **Fixed 2026-11-02** (collapse table
   above; magic skill gain wired too).
3. Starter package ignores the death-knight starting exception (level 55,
   Ebon Hold, runes) and treats DK as a level-1 class.

**P1 — design decisions needed before those systems ship**

4. ~~Missing Mortal skills vs spec `01`.~~ **Fixed 2026-11-02**: all 28
   skills exist; remaining work is gain sources for Lumberjacking, Carpentry,
   Material Lore, Pickpocket, Riding, Encumbrance.
5. Class mechanics policy: stances, forms, auras, totems, combat pets,
   poisons, runes/runeforging.
6. Mastery respec (mentor/free-respec window) is specified but not
   implemented.
7. ~~`03` zone map missing the 10 zones listed in §5.~~ Fixed 2026-11-02.

**P2 — doc/polish**

8. Combat log, statistics panel, outdoor PvP objectives, guild bank policy,
   deserter/vote kick, ammo/reagents, phasing/vehicles policies.
9. Hunter pet talents (Tenacity/Ferocity/Cunning) need an explicit
   "removed" or "reused" line.
10. Glyph/inscription conversion should state what happens to the vanilla
    glyph UI (currently unreachable because the talent frame never opens).

## 9. AzerothCore Toggles for Vanilla Systems

Research notes for disabling / enabling / customizing vanilla behaviour
without core edits. Values are from the pinned core's
`worldserver.conf.dist` and `WorldConfig.cpp`; the local realm config is
`azerothcore/env/dist/etc/worldserver.conf` (root-owned — edit it through
the `mw-ac-run` container).

### 9.1 Skill gain and talent points

| Setting / hook | Core behaviour | Mortal setting |
|---|---|---|
| `SkillGain.Weapon` | Rate for vanilla weapon-skill gain on hit | **0** (Mortal counter owns progression) |
| `SkillGain.Defense` | Rate for vanilla defense-skill gain when hit | **0** |
| `SkillGain.Gathering` | Rate for gathering skill-ups | 1 until Mortal gathering replaces it |
| `SkillGain.Crafting` | Rate for crafting skill-ups | 1 until Mortal crafting replaces it |
| `AlwaysMaxWeaponSkill` | Max weapon/defense on login and level-up | **1** (keeps hit/defense math maxed while gain is off) |
| `AlwaysMaxSkillForLevel` | Max **all** skills on login/level | 0 (would break professions) |
| `Rate.Skill.Discovery` | Multiplier for skill discovery | 1 |
| `SkillChance.Orange/Yellow/Green/Grey` | Crafting skill-up chance by recipe colour | defaults |
| `Rate.Talent` | Multiplies `CalculateTalentsPoints()` | **0** |
| `Rate.Talent.Pet` | Pet talent points | 1 (no combat pets yet) |
| `TalentsInspecting` | Whether players can inspect talents | default |
| `NoResetTalentsCost` | Free talent resets | default |
| `PlayerScript::OnPlayerCalculateTalentsPoints` | Hook that can rewrite points before `Rate.Talent` | **implemented: always 0** |
| `PlayerScript::OnPlayerGiveXP` | Hook that can rewrite XP gain | **implemented: amount = 0** |

Verified in the pinned core: `PlayerUpdates.cpp` (`UpdateDefense`,
`UpdateWeaponSkill`), `Player.cpp` (`CalculateTalentsPoints` calls the
script hook), `WorldConfig.cpp` (defaults).

Because gain is off, `MortalLevel::OverridePlayerLevel` calls
`Player::UpdateSkillsForLevel()` and, when `AlwaysMaxWeaponSkill` is on,
`Player::UpdateSkillsToMaxSkillsForLevel()` after each derived-level change.
That keeps the vanilla max in step with the derived level (5 at level 1,
125 at level 25) so disabling gain does not create a hidden miss penalty.

### 9.2 Dungeon Finder / PvP / Wintergrasp

| Setting | Meaning | Mortal setting |
|---|---|---|
| `DungeonFinder.OptionsMask` | Bitmask: 1 = dungeon finder, 2 = raid browser, 4 = seasonal bosses | **0** (disabled; replaced by LFG boards) |
| `DungeonFinder.CastDeserter` | Deserter debuff on RDF leave | irrelevant at mask 0 |
| `LFG.MaxKickCount` / `LFG.KickPreventionTimer` | Vote-kick limits | defaults |
| `Battleground.CastDeserter` | Deserter on BG leave | default |
| `Battleground.GiveXPForKills` | XP from BG kills | 0 (XP is zeroed anyway) |
| `Battleground.PrepTime` | BG prep seconds | default |
| `Wintergrasp.Enable` | Toggle Wintergrasp | 1 (unreachable at max 25; siege system replaces it) |
| `Wintergrasp.PlayerMinLvl` | Minimum level to join WG | 75 (vanilla) |
| `Wintergrasp.PlayerMax/PlayerMin` | WG participant bounds | defaults |

### 9.3 Level, creation, economy, commands

| Setting | Meaning | Mortal note |
|---|---|---|
| `Expansion` | 0 = vanilla, 1 = TBC, 2 = WotLK | 2 (3.3.5a client) |
| `MaxPlayerLevel` | Core level cap | 80; Mortal derives 1–25 via `SetLevel` |
| `StartPlayerLevel` | New character level | 1 |
| `StartPlayerMoney` | Starting copper | 0 |
| `CharacterCreating.MinLevelForHeroicCharacter` | DK creation requirement | 55 (vanilla); Mortal DK policy TBD |
| `HeroicCharactersPerRealm` | DK slots per realm | 1 |
| `AllowPlayerCommands` | Allows non-GM `.commands` | **1** — required for `.mw` |
| `Rate.XP.Kill/Quest/Explore/...` | XP rates | irrelevant (module zeroes XP) |
| `MaxPrimaryTradeSkill` | Number of primary professions | 2 (vanilla) |

### 9.4 Hooks available in the pinned core

Useful for future Mortal systems without core edits:

- `OnPlayerCalculateTalentsPoints` — zero/rewrite talent points.
- `OnPlayerGiveXP` — zero/rewrite XP.
- `OnPlayerSpellCast` — school-based Mortal magic skill gain (implemented).
- `OnPlayerLevelChanged`, `OnPlayerUpdateZone` — derived level / risk zones.
- `OnPlayerBeforeSendChatMessage` — chat/command gating.
- `UnitScript::OnDamage` — defense-skill gain when Mortal defense is wired.
- Not in this pin (upstream only): `OnPlayerCanLearnTalent`,
  `OnPlayerCanLearnSpell` — use after the deferred core update.


## 10. Spec-84 Stat Engine v1 (2026-11-02)

`modules/mod-mortal/src/MortalStats.{h,cpp}` now makes Mortal progression
affect real combat values:

- Base attributes are written with `SetCreateStat` from
  `character_mortal_attributes`; gear still adds through the normal modifiers.
- Max health is overridden to `50 + STA*10` (+ gear raw HP) via
  `OnPlayerAfterUpdateMaxHealth`.
- Max mana is overridden to `100 + INT*10` (+ gear) via
  `OnPlayerAfterUpdateMaxPower` (mana classes only).
- Melee AP is `2*STR + 0.5*AGI + weaponSkill/5`; ranged AP is
  `2*AGI + 0.5*STR + weaponSkill/5`, via
  `OnPlayerAfterUpdateAttackPowerAndDamage`.
- Spell power is `2*INT + 0.5*SPI + bestMagicSkill/5`, applied through
  `ApplySpellPowerBonus` with per-player delta tracking.
- Melee outcome hook adds `weaponSkill/5` to attack skill and
  `weaponSkill/50` to crit; defense adds `defenseSkill/5` to defense skill.
- `MortalLevel::OverridePlayerLevel` re-applies stats so weapon-skill AP
  follows the maxed vanilla skill value.

Also implemented 2026-11-02: defense skill gain from melee damage (max once
per 2s), `.mw mastery respec` (refunds invested mastery, removes gifts),
SPI-based mana regen (`2 + SPI*0.1`/s, 0.3x while casting), 28 Mortal skills,
and vanilla gathering/crafting gain mirroring.

`MortalGathering` also grants the trainer-gated baseline on login: Mining,
Herb Gathering, Skinning, Fishing, Smelting, Find Minerals/Herbs/Fish, and the
Mining Pick / Skinning Knife / Fishing Pole (idempotent; added to inventory if
missing).

Still not wired: armor masteries, final attribute overflow normalization with
gear, shrine/resting regen bonus, gain sources for the custom-only skills.
