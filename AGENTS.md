# Working in this checkout

MortalWarcraft is the realm/launcher/content side of the workspace: the
AzerothCore 3.3.5a module (`modules/mod-mortal`), the custom addon
(`addons/MortalUI`), the unified launcher (`unified-launcher`), the profile
service, the site, and design docs (`docs/`). The core itself is the
`azerothcore/` submodule; our core patch is the MORTAL prepared statements in
`azerothcore/src/server/database/Database/Implementation/CharacterDatabase.{h,cpp`
plus the final attribute clamp/normalization in
`azerothcore/src/server/game/Entities/Unit/StatSystem.cpp` (spec 84) and the
unlocked-chest use path in
`azerothcore/src/server/game/Entities/GameObject/GameObject.cpp` (custom
Fallen Log nodes).
Module source of truth is `modules/mod-mortal/` — it is rsync'd into
`azerothcore/modules/mod-mortal/` before building. The realm runs locally in
docker (`mw-ac-build`, `mw-ac-run`, `mw-mysql`); realm binaries must be built
for the local container/host glibc, never shipped from the dedi (glibc 2.43).

## Live dedi deployment (`hashhard-dedi`)

The Mortal realm also runs on the dedi alongside Chronicle Realm 2, sharing one
authserver/auth DB. Local docker remains the dev path; the dedi is the live target.

- Systemd units: `chronicle-auth` (port 3724, shared auth DB `acore_chronicle_auth`),
  `chronicle-world` (port 8085, Realm 2), `mortal-world` (port 8086, this realm).
  UFW opens 22/80/443/3724/8085/8086.
- Core pin for this realm: `4545ca3e` (older than Chronicle's `81da84f0e`) — different
  pins per realm is a decided deviation from the original same-pin plan.
- This realm's worldserver must run with `RealmID = 2` (live value). The default
  `RealmID = 1` makes it manage Chronicle's `realmlist` row while its own row stays
  flagged offline (flag 2) — the realm then disappears from clients.
- Account creation: use the worldserver console `account create` or an SRP6 script that
  interprets the verifier digest **little-endian** (AC `BigNumber` default). A big-endian
  hand-rolled verifier passes a same-bug test client but fails the real 3.3.5a client
  with "invalid password" (seen on both stacks, 2026-11-09).
- Dedi paths: code `~/mortalwarcraft/repos/MortalWarcraft/azerothcore`, install
  `~/mortalwarcraft/env/dist`, data `~/mortalwarcraft/server-data`.
  Chronicle lives under `~/chronicle-test/realm2/azerothcore` with data
  `~/chronicle-test/server-data`. Never mix the two data dirs (different core pins).

## Live verification

- Checklist: `docs/VERIFICATION-LIVE.md`. Run it after each realm build and
  mark ✅/❌; it covers stats, skills, mastery, starter, zones, talents/RDF,
  commands, and launcher patching.
- Stat engine: `modules/mod-mortal/src/MortalStats.{h,cpp}` (spec 84 v1).

## Vanilla-system toggles

Vanilla skill gain and talents are disabled through the realm config
(`azerothcore/env/dist/etc/worldserver.conf`, root-owned; edit via the
`mw-ac-run` container): `SkillGain.Weapon/Defense = 0`,
`AlwaysMaxWeaponSkill = 1`, `Rate.Talent = 0`,
`DungeonFinder.OptionsMask = 0`. The module also implements
`OnPlayerCalculateTalentsPoints` (always 0) and zeroes XP. Full toggle
research: `docs/specs/109-vanilla-335-feature-coverage.md` §9.

## AzerothCore upstream updates (deferred plan)

- Pinned at `4545ca3` (2025-11-18). Checked 2026-11-02: upstream `master`
  is ~3,463 commits ahead (HEAD 2026-10-31).
- Do NOT update mid-feature. Finish and test the current feature set on the
  pin first, then do the update as a standalone task.
- Merge surface is tiny and clean: upstream never touched our MORTAL
  statement lines, and all PlayerScript/ScriptMgr changes in range are
  additive new hooks.
- API notes (verified 2026-11-02):
  - `ChatCommand.h` unchanged in 11 months; the RBAC rewrite explicitly
    preserves `SEC_*` levels ("RBAC permissions start at 200, SEC_* levels
    are 0-4"), so SEC_PLAYER `.mw` commands keep working.
  - After updating, use the new `OnPlayerCanLearnTalent` /
    `OnPlayerCanLearnSpell` hooks to replace the `SetFreeTalentPoints(0)`
    hack, and `OnPlayerBeforeGetLevelForXPGain` if XP handling changes.
  - Breaking: `acore_string` moved to DB rows (#28281). World updates apply
    the rows automatically, but verify the derived-level message renders
    after migrating.
- Update procedure:
  1. Back up the `acore_*` databases (container `mw-mysql`).
  2. Update the submodule pin, merge, resolve (expect the statement enum
     tail to merge cleanly).
  3. Full local rebuild (`mw-ac-build`, `-j8` to stay cool; no concurrent
     cargo builds against the same target dir).
  4. Start worldserver with updates enabled, confirm migrations apply.
  5. Retest: login, starter package, `.mw` commands, mastery invest,
     launcher MMO patch check/install.
