# Survivors of Azeroth — Master Vision and Execution Plan

> **Audience:** AI Agents and Human Developers.  
> **Purpose:** A single, authoritative, unambiguous blueprint consolidating all 8 prior plan/spec documents into the optimal and most efficient critical path to completion.  
> **Status:** Active Master Specification.

---

## 0. Executive Charter & Non-Negotiable Boundaries

To ensure no agent or developer is confused or takes conflicting approaches, these core constraints take absolute precedence:

1. **Standalone Engine:** The game is a dedicated Rust / Bevy client (`warcraft-survivors`), built from `src/azeroth-survivors-re/crates/benilla-app/src/survivors/`. It is **not** an AzerothCore C++ module, nor is it an in-game WoW Lua addon.
2. **Asset Standard (Decision D1):** True 3.3.5a assets (WDT, ADT, M2 v264, WMO, BLP) loaded via the `mpq335://` protocol. 1.12 assets serve only as interim fallbacks.
3. **Clean-Room Policy:** Mechanics, math, and UX flows are cloned from the reference ([wow.aethus.pl](https://wow.aethus.pl)), but all strings, item names, lore flavor, and card faces are **re-authored** (e.g. *Echoforged*, *Stormbound*). Never copy Blizzard or upstream code/prose verbatim.
4. **Progression Paradigm:** Progress is strictly **per-class** (talents, gear stars, unlocked zones, feats). All classes start in **Elwynn Forest** (`START_MAP = 5`) and unlock the chain in ascending order via `ZONE_ORDER`.
5. **Multiplayer Model:** Host-authoritative peer-to-peer over a lightweight relay (UDP snapshots). Solo runs are simulated entirely locally without network dependency.

---

## 1. Baseline Reality (What Works Today)

The codebase currently contains **~26,300 lines of solid Rust code** in `src/azeroth-survivors-re/crates/benilla-app/src/survivors/`:

| Subsystem | Current State | Key File |
|---|---|---|
| **Combat & Spells** | 16 ability kinds (Bolt, Nova, Ground, Totem, etc.), auto-cast loop, crit rolling, DoTs, CC | [`abilities.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/abilities.rs) |
| **Hero & Physics** | WASD + mouse aim, avian3d terrain slide collision over 3.3.5a heightmaps | [`hero.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/hero.rs) |
| **Card Drafting** | 3-card draft, rarity tiers (Common $\to$ Legendary), shine animation, 1/2/3 hotkeys, banish | [`cards.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/cards.rs) |
| **Classes & Roster** | 10 classes (9 classic + Death Knight), 8 playable races with racial passives | [`data.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/data.rs) |
| **Gear & Talents** | 12 gear slots, 4 armor families, 5-star forge system, survivor-flavored 3-tree talents (5 ranks/node), unlimited PoE-style Paragon nodes | [`gear.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/gear.rs), [`talents.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/talents.rs) |
| **Zones & Maps** | 20 mapped battlegrounds across 5 `ZoneKind` categories (Open, BG, Arena, Raid, Dungeon) | [`data.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/data.rs) |
| **Difficulty & Rules** | Normal + Heroic I–V, 8 run modifiers, rotating weekly affix system | [`data.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/data.rs) |
| **Co-op Networking** | UDP snapshot protocol, lobby browser, party HUD, remote hero interpolation, revives | [`net.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/net.rs), [`coop.rs`](../../azeroth-survivors-re/crates/benilla-app/src/survivors/coop.rs) |

---

## 2. The Core Vision: Four Defining Systems

```mermaid
flowchart TD
    subgraph Vision ["The Complete WotLK Survivors Experience"]
        A["1. Base-Game Grouping Dynamics<br/>Party HP scaling, threat aggro, multi-anchor spawns"]
        B["2. Real Instance Queues<br/>Random Dungeons, BGs, Arenas, Raids via Map.dbc"]
        C["3. WotLK Theming & Northrend<br/>Borean, Icecrown, Ulduar, DK Runic Power, Arthas"]
        D["4. Unified Meta & Economy<br/>Local-first saves, cross-game Mortal Points ledger"]
    end
    A --> CoreLoop["Balanced 1-5 Player Co-op"]
    B --> CoreLoop
    C --> Atmosphere["Authentic WotLK Fantasy"]
    D --> Longevity["Persistent Progression & Cross-Play"]
```

### System 1: Grouping Dynamics & Scaling (Base-Game Blueprint)
In World of Warcraft, 5-man dungeons and raids have balanced enemy scaling and aggro dynamics. In Survivors co-op, we replicate this with:
1. **Dynamic Party Scaling:**
   $$\text{Trash HP} = \text{Base HP} \times \left(1.0 + 0.55 \times (N - 1)\right)$$
   $$\text{Boss HP} = \text{Base HP} \times \left(1.0 + 0.85 \times (N - 1)\right)$$
   *(where $N$ is active party size)*.
2. **Role & Proximity Aggro:** Enemies acquire the nearest non-downed target, weighted by armor/tank threat (Warriors/Paladins/DKs generate $1.3\times$ threat weight).
3. **Multi-Anchor Distributed Spawns:** Instead of spawning exclusively around Host Player 1, spawn waves rotate across living party member positions or spawn along the party's outer bounding hull.

### System 2: Matchmaking & Random Instance Queues
Leveraging real instance `Map.dbc` rows already integrated into `ZoneKind`:
- **Random Dungeon:** Pools Zul'Farrak (209), Scarlet Monastery (189), Utgarde Keep (574), Gundrak (604).
- **Random Battleground:** Pools Warsong Gulch (489), Arathi Basin (529).
- **Random Arena:** Pools Ring of Valor (618), Dalaran Arena (617).
- **Random Raid:** Pools Naxxramas (533), Ulduar (603), Icecrown Citadel (631).
- **Auto-Match Incentives:** Documented `Auto-match ×2` loot multiplier, +1 free card reroll for 5/5 randoms, and host luck bonus.

### System 3: True WotLK Theming
- **Northrend Campaign Echoes:** Expand beyond Borean Tundra into Dragonblight, Grizzly Hills, Storm Peaks, Icecrown, and Ulduar.
- **Death Knight Authenticity:** Add missing mobility skill (`Death's Advance`), Runic Power HUD bar (`0x00D1FF`), and full Frost/Unholy/Blood ability cards.
- **Atmosphere:** Pre-boss warning banners (*"Kel'Thuzad approaches..."*), cold-blue grade filter on Northrend maps, and Lich King finale encounter.

### System 4: Unified Meta & Cross-Game Identity
- **Durable Local-First Saves:** Move beyond volatile session storage to versioned profile records (`profile.v1.json`).
- **Cross-Game Mortal Points:** Earned from clears and auto-matched runs, validated via host receipt, spendable in the launcher / web portal.

---

## 3. The Optimal 4-Phase Critical Path

```mermaid
flowchart LR
    P1["Phase 1:<br/>Combat & Party Engine<br/>(Immediate Stability)"] --> P2["Phase 2:<br/>WotLK Content & DK<br/>(Thematic Identity)"]
    P2 --> P3["Phase 3:<br/>Queues & Instances<br/>(Social Matchmaking)"]
    P3 --> P4["Phase 4:<br/>Persistence & Launcher<br/>(Production Polish)"]
```

### Phase 1: Core Combat & Grouping Dynamics (High ROI, Quick Execution)
*Goal: Fix gameplay bugs, camera feel, and multiplayer steamrolling immediately.*

1. **Fix Death Knight Mobility:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/mobility.rs`
   * Action: Add entry for class ID `6` (Death Knight) with `Death's Advance` (`Move::Haste(1.5)`, 12.0s cooldown, removes slows/roots).
2. **Implement Party Scaling in Spawn Loop:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/enemies.rs`
   * Action: In `spawn_enemy`, scale `hp` and `damage` by `run.party_max` using the dynamic party formula.
3. **Multi-Player Threat Targeting:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/enemies.rs`
   * Action: In `move_enemies`, query all living heroes (local `Hero` + non-downed `RemoteHero`s) and target the closest player (with $1.3\times$ preference for tank classes).
4. **Multi-Anchor Spawning:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/enemies.rs`
   * Action: Rotate spawn centers between all active living party members instead of pinning to `hero.single()`.
5. **Card QoL:**
   * Format before $\to$ after stat deltas (`Damage: 20 -> 26`) on card offer descriptions in `hud.rs`. Camera remains in upstream-style unlocked orbit (`CamMode::Orbit`) by default.

---

### Phase 2: WotLK Theming & Northrend Campaign
*Goal: Immerse players in true Wrath of the Lich King environments and class fantasy.*

1. **Northrend Zone Expansion:**
   *DONE 2026-11-10:* Dragonblight, Grizzly Hills, Storm Peaks and Icecrown (map 571) plus Ulduar (603) are live as a five-zone chain after Ring of Valor; centres were probed flat in the 3.3.5a tiles and rosters re-authored on client display ids.
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/data.rs`
   * Action: Add `MapDef` entries for:
     * **Dragonblight** (`map: 571`, Wyrmrest Temple arena)
     * **Grizzly Hills** (`map: 571`, furbolg/trapper roster)
     * **Storm Peaks** (`map: 571`, iron dwarf/giant roster)
     * **Icecrown** (`map: 571`, scourge citadel gate, Lich King finale)
     * **Ulduar** (`map: 603`, titan constructs, Flame Leviathan / Yogg-Saron)
2. **Death Knight Runic Power & Spec Cards:**
   *DONE 2026-11-10:* four native DK cards (Howling Blast, Scourge Strike, Death Strike, Army of the Dead) replaced the borrowed mage/warlock ones; runic power banks from damage/kills to 100 and feeds +0.1% damage per point via Runic Mastery, with a cyan bar under the hero plate.
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/hud.rs`
   * Action: If `class.id == 6`, color power bar cyan (`0x00D1FF`) and label as "Runic Power". Ensure Frost, Blood, and Unholy abilities (Howling Blast, Scourge Strike, Death Strike, Army of the Dead) exist in `ABILITIES`.
3. **Pre-Boss Warnings:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/enemies.rs`
   * Action: 5 seconds before a scheduled boss arrives, display dramatic banner announcement (`run.banner = Some((format!("{} approaches!", boss_name), 4.0))`).

---

### Phase 3: Matchmaking & Instance Queues
*Goal: Deliver one-click queueing into real WoW battlegrounds, dungeons, and raids.*

1. **Queue Category Definitions:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/data.rs`
   * Action: Define queue pools grouping `MapDef` by `ZoneKind` (Random Dungeon, Random BG, Random Arena, Random Raid).
2. **Quick Play UI Enhancements:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/coop.rs`, `menu.rs`
   * Action: Add direct queue buttons for random instance types alongside the zone picker.
3. **Auto-Match Multipliers:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/loot.rs`, `hud.rs`
   * Action: Wire the $2\times$ drop bonus and display `Auto-match ×2` tag in the party frame when matched via Quick Play.

---

### Phase 4: Progression, Persistence & Launcher Integration
*Goal: Ensure player state is durable, backed up, and integrated with the launcher.*

1. **Profile Serialization:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/talents.rs`
   * Action: Ensure the v9 save system safely preserves gear stars, talent ranks, Paragon points, and unlocked zones with automatic rolling backups.
2. **Cross-Game Point Receipts:**
   * File: `src/azeroth-survivors-re/crates/benilla-app/src/survivors/recap.rs`
   * Action: On run victory, output a verified receipt payload (Zone, Heroic Tier, Party Size, Kills, Duration) for consumption by the Mortal launcher.
3. **Launcher Manifest Integration:**
   * File: `src/MortalWarcraft/launcher/`
   * Action: Expose Survivors as an independent launcher catalog tab with auto-updating client binaries.

---

## 4. Architecture Contracts & Precise Code Signatures

For any agent implementing Phase 1 and 2, follow these exact signatures:

### 1. Death Knight Mobility Signature (`mobility.rs`)
```rust
(
    6, // Class ID 6: Death Knight
    Mobility {
        spell: 48265, // Death's Advance
        name: "Death's Advance",
        kind: Move::Haste(1.5),
        cooldown: 12.0,
        secs: 5.0,
        desc: "Break free of all movement impairing effects and surge forward with 50% increased speed for 5 sec.",
    },
)
```

### 2. Party Scaling Formula Signature (`enemies.rs`)
```rust
fn party_scaling_mult(party_size: u8, is_boss: bool) -> f32 {
    let extra_players = (party_size.max(1) - 1) as f32;
    if is_boss {
        1.0 + 0.85 * extra_players
    } else {
        1.0 + 0.55 * extra_players
    }
}
```

### 3. Multi-Hero Target Acquisition Signature (`enemies.rs`)
```rust
struct HeroTarget {
    entity: Entity,
    pos: Vec3,
    threat_weight: f32, // 1.3 for Tank classes (Warrior=1, Paladin=2, DK=6), 1.0 for others
}

fn pick_closest_threat(enemy_pos: Vec3, targets: &[HeroTarget]) -> Option<(Entity, Vec3)> {
    targets.iter().min_by(|a, b| {
        let da = (a.pos - enemy_pos).length_squared() / a.threat_weight;
        let db = (b.pos - enemy_pos).length_squared() / b.threat_weight;
        da.total_cmp(&db)
    }).map(|t| (t.entity, t.pos))
}
```

---

## 5. Verification & Developer Workflow

Agents modifying the Survivors codebase must verify all work using these bounds:

1. **Offline Type Check:**
   ```bash
   cargo check -p warcraft-survivors --offline
   ```
2. **Offline Build (8 threads, nice 15):**
   ```bash
   nice -n 15 cargo build -j8 --offline -p warcraft-survivors
   ```
3. **Unit Tests:**
   ```bash
   nice -n 15 cargo test -j8 --offline -p benilla-app --lib survivors::
   ```
4. **Headless Gameplay Simulation:**
   Run the built-in automated bot on temp saves to verify changes without human interaction:
   ```bash
   BENILLA_HOME=/tmp/test-survivors WOW_SURVIVORS_AUTO=1 timeout 20s ./target/debug/warcraft-survivors
   ```

---

## 6. Document Map & Reference Hierarchy

When deeper context is required, refer to these canonical documents:
- **Mechanics & Delta Parity:** [`UPSTREAM-PARITY-SPEC.md`](../../../UPSTREAM-PARITY-SPEC.md)
- **3.3.5a Format & Terrain Spike:** [`ASSET-PIPELINE-3.3.5A.md`](ASSET-PIPELINE-3.3.5A.md)
- **Multiplayer & Matchmaking Spec:** [`../parity/upstream-azeroth-survivors-0.129.md`](../parity/upstream-azeroth-survivors-0.129.md)
- **Workspace Toolchains & Rules:** [`../../../AGENTS.md`](../../../AGENTS.md)
