# Mortal Warcraft — realm + Survivors design and architecture plan (v0.1)

Status: proposal for sign-off. Time is unconstrained; sequence matters more than dates.
Scope: one product, two games — the **Mortal Warcraft MMO realm** (3.3.5a AzerothCore custom)
and **Survivors of Azeroth** (action-survivors mode) — sharing identity, progression, social
and economy, without cloning the upstream client feature-for-feature.

## Decision record — 2026-10-30

| ID | Decision | Consequence |
|---|---|---|
| D1 | **True 3.3.5a assets for Survivors**, not 1.12 proxies | New asset/data layer on the 3.3.5a client; engine spike is the critical path |
| D2 | **Standalone Survivors client**, launched by the Mortal launcher (not inside the MMO client) | Shared account/progression, separate render/sim; launcher must become multi-game |
| D3 | **9 classes at launch**, Death Knight as an account unlock | Content scope starts with the classic nine; DK campaign later |
| D4 | **Cosmetic-only shop** | Points buy looks/frames/emotes, never power or run convenience |
| D5 | Asset layer = **warcraft-rs crates** (MIT/Apache) + Bevy, replacing benilla's 1.12 format layer | Feasibility probe passed; see [`ASSET-PIPELINE-3.3.5A.md`](ASSET-PIPELINE-3.3.5A.md) |
| D6 | Launcher evolution is in scope, but it is **single-game today**; the multi-game catalog is a P1 workstream | Do not assume existing multi-game support |
| D7 | A clean 3.3.5a build-12340 client is required for base assets; the Frostmourne repack is protected | Asset spike cannot finish on maps until it is provided; do not bypass protection |

Evidence for D5: `wow-mpq` 0.7.0 opens the build-12340 `common.MPQ` (MPQ v3, hi-block) and resolves
`Azeroth.wdt`, `Azeroth_30_48.adt`, `Northrend.wdt`, `Northrend_33_24.adt`, and `HumanMale.m2`
where our 1.12 MPQ reader finds nothing.

Spike status (2026-10-30): MPQ reading, DBCs, BLP and HD-model extraction are proven; the
Frostmourne repack's base `common.MPQ` is protected (data extracts as zeros/garbage), so **maps
need a clean 3.3.5a client**; `wow-m2` rejects real v264 models (header/array bug), so runtime
model loading needs a parser fix or an offline conversion pipeline. Details in
[`ASSET-PIPELINE-3.3.5A.md`](ASSET-PIPELINE-3.3.5A.md) §4b.

---

## 0. Executive summary

The project is not "port Azeroth Survivors". It is "build Mortal Warcraft, with a survivors mode
that feels native to it." Upstream remains a **reference for mechanics and UX**, not a template.

The asset-era decision is **resolved: true 3.3.5a** (D1). The practical consequence is not a
from-scratch engine: the Survivors app/sim/netcode survive, and the **asset/data layer** is replaced
with [warcraft-rs](https://github.com/wowemulation-dev/warcraft-rs) format crates plus a new Bevy
world/render path. A feasibility probe already reads the build-12340 repack (`common.MPQ`,
WDT/ADT/M2/DBCs) where the 1.12 format layer cannot.

The second gate is also resolved (D2): Survivors is a **standalone client** with shared account and
progression, not a mode inside the 3.3.5a client. Action-survivors scale (hundreds of units, 30 Hz
snapshots) is wrong for the MMO client's UpdateObject model.

The launcher is the joining surface (D6). The current `MortalWarcraft/launcher` is WotLK-only
(client path, integrity, DBC patches, addons, realmlist); a multi-game catalog with one account and
per-game manifests is a P1 workstream, not an existing capability.

---

## 1. Product identity

**Mortal Warcraft** — a persistent 3.3.5a realm with custom systems (attributes, crafting, territory,
siege, bounty, contracts, caravans, regional banks, risk zones, dynamic ecosystem, notoriety).

**Survivors of Azeroth** — a fast, 16–20 minute, class-driven survivors run set in "echoes" of
Azeroth: the same places and class fantasies as the realm, distorted into a survival arena. Runs
are the loop; the realm is the home.

### Pillars

1. **Class fantasy first.** A Warrior should feel like a Warrior from the realm; a Death Knight
   should feel like a Death Knight. Cards express specialization, not generic upgrades.
2. **One account, two games.** Identity, friends, guild, achievements, points and cosmetics carry
   across. Progress is legible in both directions, never mandatory in either.
3. **Co-op is the default social loop.** Five-player runs, quick play, guilds of ten, revive and
   reconnect that work.
4. **Fair economy.** Earned currency, cosmetic-first shop, no pay-to-win, transparent odds.
5. **Open and play.** No login wall for solo; one-tap profile when you want online features.
6. **Readable and accessible.** Exact deltas on every card, gamepad/touch support, localization.
7. **Modular content.** Data-driven classes, cards, zones, affixes and feats so seasons and mods
   do not require engine work.

---

## 2. Architecture

### 2.1 Two games, one contract

| Layer | Realm (MMO) | Survivors | Shared? |
|---|---|---|---|
| Simulation | AzerothCore 3.3.5a (server) | Rust/Bevy host-authoritative (client) | No |
| Assets | 3.3.5a client data | 3.3.5a client data (user-owned) | No (contract only) |
| Class/spell source | 3.3.5a DBC + server scripts | versioned content pack generated from 3.3.5a | **Yes (source of truth)** |
| Account/identity | web auth + game account | same identity, device flow | **Yes** |
| Saves/progression | character DB | survivor profile in shared ledger | **Yes (nested)** |
| Friends/guilds/chat | realm social graph | same graph, scoped to survivors | **Yes** |
| Currency/points | realm + survivor earns, shop spends | same ledger | **Yes** |
| Matchmaking/relay | realm group finder (later) | relay + Quick Play | Partly |
| Launcher/patcher/web | Tauri/React + website | same launcher, mode select | **Yes** |
| Telemetry/moderation | realm ops | same service | **Yes** |

The **content pack** is the seam that makes Option C possible: class, ability, talent, gear and
card definitions are data (JSON/binary) generated from 3.3.5a sources. The Survivors sim consumes
the pack; the renderer consumes an asset era. Engine work (3.3.5a formats) can land later without
redesigning gameplay.

### 2.2 Services

- **Identity** — one-tap profile (random name), device flow, later email/oauth link. Issues
  short-lived tokens; maps to an AzerothCore account for the realm.
- **Profile/save** — versioned survivor save per account, cloud sync, export/import, last-5
  rotating backups. Server is authoritative for online saves; offline local saves merge only by
  explicit import.
- **Ledger** — append-only points/marks/feat events, run receipts, anti-abuse, shop balances.
- **Social** — friends, invites, presence, 10-guilds, block/report, chat moderation.
- **Matchmaking/relay** — lobby directory, Quick Play buckets, regional relays, dedicated and
  community hosts, quality scoring.
- **Telemetry** — run outcomes, balances, disconnect reasons, performance; privacy-scoped.
- **Web/launcher** — realm news, account, shop, downloads, patch manifests (chunked/resumable).

### 2.3 Clients

- **Realm client:** user-owned 3.3.5a client + MW patch MPQs + MortalUI addon. We do not ship
  Blizzard client data.
- **Survivors client:** our Rust/Bevy build. Native first (Linux/Windows), web (WebGPU) second,
  mobile exploratory. It owns its renderer, input, UI and sim; it is not an MMO client plugin.
- **Launcher:** one entry point, two modes, one updater, one account.

### 2.4 Networking and hosting

- Host-authoritative sim, star topology: guests ⇄ relay ⇄ host. UDP snapshots/inputs, reliable
  ordered events (chat, revive, phases), prediction + interpolation, AoI tiers.
- Ladder: player hosts → host-quality scoring → regional relays → community headless hosts →
  official dedicated sims for hot buckets. Lobbies carry `official`/`region`; Quick Play prefers
  official → quality → anyone.
- QoS: 10–30 KB/s per guest, 10–15 Hz snapshots, loss-adaptive rate, per-guest RTT/loss.
- Failure: host loss degrades guests to solo with a toast (every client sims fully); reconnect
  keeps the slot with a token; run start is host-only.

#### 2.4.1 Host-authoritative combat/vitals — increment plan

Shipped state and the remaining slices, newest first:

1. **Vitals intake (shipped).** `Event::Hit { guest, raw }`: the host's horde lands real hits on
   guest avatars; the guest mitigates through its own stats (armor/thorns stay client-side) and
   its local horde swings for show only while connected. Solo/host-hero intake unchanged.
2. **Unit mirror (shipped, flag-gated).** Guests consume the host's AoI unit rows from every
   snapshot (`Snapshot.units` — the decoder already maintains the full current set, removals
   included): interp buffers per unit id plus the seen-set diff behind `WOW_NET_UNITS=1`
   (off by default).
3. **Ghost entities + local horde suppression (shipped, flag-gated).** Snapshot rows carry only
   a 7-bit display hash, so real spawn metadata rides the reliable channel as
   `Event::UnitSpawn { unit, display, scale10, boss }` — exactly once per unit id per run.
   Ghosts (`RemoteUnit`) render the host's models at the host's scale, interp from the row
   stream, and despawn when their id leaves the set. A guest on the flag stops ring-spawning
   its local horde (`spawn_enemies`/`move_enemies` gate). Health display works through the
   existing boss frame (ghosts carry `Enemy`); each snapshot snaps `Enemy.hp` over local
   optimistic damage, with a grow-only max so bars never overfill (the true max is the
   host's; the guess covers the deterministic scaling). Remaining: a real co-op session to
   tune ghost motion before the flag flip.
4. **Attack intents (shipped, flag-gated).** Ghosts also wear `Enemy`, so the guest's whole
   targeting/hit pipeline works unchanged: a landed hit (and DoT ticks) is instant local
   feedback plus `Event::Attack { unit, raw, crit }`. The host resolves the wire id back to
   its sim and applies the damage as an ordinary hit (trust model as today's Meter reports;
   signed receipts later). A ghost's death is the host's to decide — no local kill, loot,
   or corpse on the guest.
5. **Death/loot attribution (shipped, flag-gated).** `Hit` carries the guest whose intent
   landed the blow (`Hit::from_guest`); on a guest last-hit kill the host queues
   `Event::Award { guest, xp }` and the guest applies it through the same growth formula an
   XP gem uses. Items stay host-side until loot shipping exists; DoT kills credit the host's
   run (no per-dot guest id). Trust level as today's shared-kill credit; signed receipts
   close it.

---

## 3. Class, card and build design (the heart)

### 3.1 Source of truth

Generate from 3.3.5a:

- classes, specs, roles, resources (rage/energy/mana/runic power), racials;
- spell schools, cooldowns, ranges, cast times, damage/heal coefficients;
- talent trees, ranks, prerequisites, exclusivity, capstones;
- gear slots, armor types, set ids, item budgets, drop sources.

Then **re-author** the survivors layer: card names/descriptions, icons (our own or licensed),
numbers tuned for 16–20 minute runs. The realm's DBC is the semantic base; the survivors pack is
a curated projection.

### 3.2 Class model

- 10 classes, 30 specs; a run picks a **class + spec** (or class with spec-defining capstone).
- Signature ability defines the opening; resource is simplified to a readable bar/charge model.
- Racials are build modifiers, not cosmetic: e.g. Tauren health, Gnome luck, Undead
  anti-fear, Blood Elf silence, Draenei heal, Troll haste, Orc damage, Dwarf Stoneform, Human XP.
- Death Knight is an account unlock (campaign/achievement), matching its hero-class identity.
- Cross-class power comes from companions, boons and gear — never from drafting another class's
  spells (class-locked pools; already enforced in the fork).

### 3.3 Card taxonomy

| Type | Slots | Source | Notes |
|---|---|---|---|
| Active ability | 6 | class/spec pool | auto-cast; upgrades 1–8 |
| Passive | 6 | class affinity list | stat/mechanic modifiers |
| Talent | persistent tree | 3.3.5a trees | outside the run, per class |
| Gear | 8 armor + weapon/offhand/ranged/back | boss drops | stars 0–5, sets |
| Jewelry | 5 run slots | caches/elites/guardians | rings/trinkets/amulet |
| Companion | 2 | rewards | fetch + instinct |
| Boon/curse | run events | affixes/shrines | risk/reward |

Draft rules: class lock; no duplicates; guaranteed new ability early; upgrade weighting by tier;
reroll (free/second), banish (once), skip-for-gold, opening hand; luck modifies rarity odds with
published disclosure.

### 3.4 Build archetypes

Every spec needs at least two viable plans (e.g. Fury vs Arms; Holy vs Retribution; Demonology vs
Destruction). Archetypes are expressed as **tags** (strike, dot, summon, aura, mobility, thorns,
execute) so cards can synergize without bespoke scripting.

### 3.5 Balance framework

- Target: trash TTK, elite TTK, boss phase lengths, wave budget, DPS/heal checks per difficulty.
- A headless simulator runs the same content pack with policy bots; balance changes are tested
  against target curves before playtests.
- Every card states exact deltas; no hidden multiplicative stacking.
- Luck, rarity and drop odds documented in-game and on the web.

---

## 4. Content model

### 4.1 Zones (echoes)

12+ zones drawn from the realm, each an "echo" with a distinct mechanic, boss schedule, loot table
and difficulty ladder. Initial slate: Elwynn, Duskwood, Warsong Gulch, Un'Goro, Arathi Basin,
Feralas, Gurubashi, Scarlet Monastery, Alterac Valley, Blackrock Mountain, Ahn'Qiraj, Naxxramas;
Northrend echoes later (Icecrown, Storm Peaks, Grizzly Hills) once assets/era allow.

Each zone: wave plan (16–20 min), elites, guardians/lairs, caches, 3–5 bosses, final boss, endless
mode, victory/defeat/recap screens, modifiers.

### 4.2 Difficulty

Normal + Heroic I–V, with multipliers for enemy health/damage, marks, loot and talent XP shown
before the run. Heroic conditions: shorter boss warnings, Relentless, Wardens, weekly affix, old
mechanics, Unforgiving, Withering, Council. Affixes: Bolstering, Sanguine, Explosive (extend with
our own later). Weekly rotation shown in the picker; co-op requires every member to have the
host's zone + difficulty open.

### 4.3 Meta content

Marks → gear stars; gold → caches/rerolls; achievement points → perks/races/companions/tabards;
talent XP per class; zone chain per class; account-wide feats; Mortal points (web shop later).

### 4.4 Seasons and events

Seasonal affix pools, rotating contracts, leaderboards per zone/difficulty/party size, cosmetic
season rewards. Seasons should not invalidate earned power; they rotate challenge and cosmetics.

---

## 5. Progression, economy, social

### 5.1 Persistence

One versioned account profile: account meta (account level, points, feats, races, companions,
perks, cosmetics), per-character progress (talent XP/ranks, Paragon level/points,
zones/difficulties, gear, codex), run history, settings.
Local-first for solo; cloud when profile tier is enabled; export/import replaces, never merges;
hourly last-5 local backups.

### 5.2 Currency

- **Gold** — run-local/cosmetic sinks (caches, rerolls, skip).
- **Marks** — per-class gear stars, difficulty-scaled, verified online.
- **Achievement points** — account-wide perks/races/companions/tabards.
- **Mortal points** — cross-product earn (victories, feats, auto-match, hosting), verified run
  receipts, append-only ledger; spend in the future web shop/MMO. No retroactive credit.

Anti-abuse from day one: online-verified runs only; signed host receipts; distinct accounts;
completion and damage-share gates; caps; replay/stat bounds; moderation.

### 5.3 Social

Friends (add by player code, invite-to-party, join-friend), 10-person guilds (roster, tag, notice,
chat later), presence across both games, block/report on every row, kids-safe defaults (filtered
names, quick-chat with randoms, open text friends-only).

---

## 6. UX and interface

- **One visual language:** realm and survivors share typography, frames, rarity colors, icon
  treatment and interaction rules; survivors is a darker, faster dialect, not a different game.
- **Onboarding:** open → random name → play solo instantly. `Create online profile` is one tap.
  Co-op is three buttons: Quick Play, Host, Join by code.
- **Readability:** exact deltas, damage-source recap, party frames with HP/downed/revive, boss
  bars, timers, transparent odds.
- **Input:** keyboard/mouse, gamepad (DS4/Xbox), touch later; rebindable; UI scale.
- **Addons:** MortalUI for the realm; survivors exposes a data/API contract (HUD, meters, timers,
  party, revive) so community UI can exist without touching the sim.

---

## 7. Legal and asset policy

- **Never redistribute** the upstream `AzerothSurvivors.exe`, its patch MPQs, or Blizzard client
  data. Upstream is a behavioral reference; its code/assets are not ours to ship.
- Realm users must own a 3.3.5a client; survivors users must own a 1.12 client for current assets
  (or we ship only our own art if we go asset-independent).
- Fan-project posture: no affiliation, clear disclaimers, no monetization of Blizzard assets;
  cosmetic shop only for our own creations/services.
- Clean-room: mechanics and UX facts may be studied; code, prose, art, audio and data dumps are
  re-authored. Keep MIT/Apache notices for our own forks.

---

## 8. Gap analysis: current state → target

| Area | Current | Target | Severity |
|---|---|---|---|
| Era/data | Survivors on 1.12 assets, 9 classes; MMO on 3.3.5a | One class/card source; era decision | **Critical** |
| Identity | local random name; no accounts | one-tap profile, device flow, realm link | High |
| Saves/meta | no save schema; pick file only | versioned profile, backups, export/import | **Critical** |
| Currency | in-run gold/gems only | marks, points, ledger, shop | High |
| Talents/gear | run cards only | 3.3.5a trees, 8-slot gear, sets, stars | High |
| Feats | none | full catalog + co-op feats + rewards | High |
| Difficulty | Normal only | Heroic I–V, affixes, modifiers | High |
| Co-op | lobby/chat/revive/quick play done; netcode solid | meter, reconnect, kick, dedicated hosts, regions | Medium |
| Social | none | friends, 10-guilds, moderation | High |
| UI | co-op modal phase 1; 1.12 glue menu/HUD | shared visual language; full screens | High |
| Hosting | public relay on one VPS | quality scoring, regions, community/official hosts | Medium |
| Platform | native debug build; no release/launcher integration | release, updater, web, gamepad/touch | Medium |
| Content | 10 maps (5 data-complete), cards partial | 12+ zones, full classes/specs/cards | High |
| Legal/assets | local Blizzard data; upstream reference | explicit policy, no upstream shipping | **Critical** |

---

## 9. Improvements over upstream (the reason to build our own)

1. **Transport and hosting:** UDP/QUIC snapshots, AoI, host-quality scoring, regional relays,
   dedicated/community hosts; no TCP head-of-line stalls.
2. **Cross-game persistence:** shared account, points and cosmetics with the MMO; cloud saves;
   versioned, exportable saves.
3. **True class/spec depth:** 3.3.5a class model (incl. Death Knight) rather than a 1.12-flavored
   subset.
4. **Co-op quality of life:** Quick Play, party-of-one rules, revive clarity, reconnect, 10-guilds,
   friends, block/report, kids-safe defaults.
5. **Fair, legible economy:** verified run receipts, transparent odds, cosmetic-first shop.
6. **Modular content:** data-driven cards/zones/affixes/feats; seasons without engine work.
7. **Accessibility and platform:** gamepad, touch exploration, UI scale, localization, web.
8. **Ops:** telemetry, moderation, backups, migrations, incident playbooks from day one.

---

## 10. Roadmap (time-agnostic, gates not dates)

**P0 — Decisions and design lock**
- Sign off: asset era (A/B/C), standalone vs integrated, monetization, launch classes (9 or 10),
  hosting tier at launch, modding stance, asset policy.
- Output: this plan revised to v1.0; one-page decision record per choice.

**P1 — Foundation (realm + shared services)**
- Identity (one-tap profile, device flow), account link, versioned save schema, ledger skeleton,
  telemetry, launcher mode select, CI/CD, backup/restore.
- Gate: create profile → play solo → save syncs → export/import round-trips → account visible on web.

**P2 — Survivors core on the chosen era**
- Content pack pipeline (3.3.5a DBC → cards), 3 classes/specs, 3 zones, 6 abilities + 6 passives,
  Normal difficulty, co-op with relay/Quick Play, results + death recap.
- Gate: 30-minute stable run, 4-player co-op, no desync, crash-free exit, save intact.

**P3 — Meta systems**
- Marks, talents, gear/stars/sets, jewelry, feats, companions/races, Heroic I–V + affixes.
- Gate: a fresh account can progress from first clear to Heroic III with all systems exercised.

**P4 — Social**
- Friends, 10-guilds, presence, chat/moderation, party persistence, host quality.
- Gate: friend invite → party → run → guild roster across sessions.

**P5 — Content scale**
- 10 classes, 12+ zones, full card pools, weekly rotation, leaderboards, seasons.
- Gate: content matrix complete; balance within target bands.

**P6 — Platform and hosting**
- Release builds, updater with chunked manifests, web client, dedicated/community hosts, regions,
  shop integration.
- Gate: public playtest with regional lobbies and a rollback plan.

**P7 — Polish**
- Accessibility, localization, performance, anti-cheat/moderation, ops runbooks.

---

## 11. Risks

- **Scope:** 10 classes × specs × cards × gear × zones is a content mountain; data-driven tooling
  and a strict content budget are mandatory.
- **Era mismatch:** 1.12 visuals with 3.3.5a class design may feel inconsistent; theme framing
  ("echoes") and proxy asset rules must be deliberate.
- **Legal:** public realm with Blizzard data and a shop needs careful asset/monetization policy.
- **Economy:** points only work with identity, verified runs and moderation; shipping them early
  creates debt.
- **Hosting:** player hosts carry the lag problem; dedicated hosts are a cost/ops commitment.
- **Upstream drift:** parity work is reference-only; do not let it re-become the roadmap.

---

## 12. Decisions and remaining questions

Resolved (2026-10-30): assets (3.3.5a), product shape (standalone via launcher), roster (9 + DK
unlock), monetization (cosmetic-only for now; gameplay monetization explicitly future work),
asset layer (warcraft-rs + Bevy).

Resolved (2026-11-04): Death Knight unlock is a Naxxramas victory (level-60 gate; Kel'Thuzad
falls, the Lich King raises you), stored as one account-wide save flag, menu-locked until then.
The gate is the player's own: a co-op guest who has unlocked the Death Knight may play it in
any party, including one whose host has not unlocked it. Q3 closed.

Still open:

1. **Engine shape after the spike:** adapter inside `benilla-app` vs a new `warcraft-survivors-335`
   crate. Decided by S6 in [`ASSET-PIPELINE-3.3.5A.md`](ASSET-PIPELINE-3.3.5A.md).
2. **Launcher scope:** multi-game catalog now, or realm-only until Survivors has a playable build?
3. **Death Knight unlock:** campaign quest, account achievement, or purchase-free milestone?
4. **Cosmetic pricing:** pure earn, earn + paid, or season pass; regional pricing.
5. **Hosting at launch:** player-hosted + relay, community hosts, or official dedicated.
6. **Modding:** realm addons only, or a Survivors data/mod API as well.
7. **Identity timing:** one-tap profile at first online feature, or local names until social ships.
8. **Content framing:** "echoes of Azeroth" (justifies era/asset reuse) or literal same-world.
9. **Progression ceiling (decided 2026-11-07; class-talent cap and Paragon nodes decided
   2026-11-10):** four separate tracks. **Account level** (1–80) is account-wide and earns
   account perks only. **In-game level** is per run (cap 120, 0.127.0's note). **In-game
   talents** are the run's drafted abilities and passives, gone at run end. **Progression
   talents** are per character in three survivor-flavored trees, capped at five ranks per
   node (a maxed tree grants its capstone); each character also has its **own Paragon
   track**, uncapped, as PoE-style stat nodes — one point per node rank, unlimited ranks,
   with the XP ladder escalating. Unspent Paragon points grant nothing: bonuses apply only
   once allocated. Paragon starts only once the account reaches level 80 and is then earned
   only from that character's verified runs.
   Paragons and progression talents are stored per character and never shared. This is the
   Survivors game's own progression and is independent of both MMO realms' account systems.
   The 2026-11-04 "account-wide Paragon" proposal stays withdrawn. Heroic damage bands are
   balanced against the expected paragon spend of the zone tier, not a hard point count.
10. **Paid autoplay (decided direction 2026-11-04, future work):** polish the
    `WOW_SURVIVORS_AUTO` autopilot into a $49 premium feature. Rationale: bots are inevitable;
    a quality first-party path that plays well with the game beats third-party bots. Terms:
    (a) online-only — entitlement is enforced server-side, which is also what makes the $49
    gate real; (b) autoplay runs are practice-flagged and earn nothing — no marks, talent XP,
    feats, records, or leaderboard entries (the §3.6 verified-runs rule); (c) autopilot
    status is visible in party frames and matchmaking; (d) the core game stays
    active-play-first (movement, combat, party setup); autoplay is a convenience tier, never
    the default or a rated path. Blocked on ID-1 identity + online entitlement. Engineering
    prerequisite regardless of price: an `autoplay` run flag that zeroes all awards at settle
    time.

The safe first engineering move is the **3.3.5a asset spike** (S0–S6) plus the P1 foundation
(identity, save schema, ledger); both are required regardless of the answers above.
