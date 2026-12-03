#include "MortalHooks.h"
#include <limits>
#include "MortalLevel.h"
#include "MortalCombatSkills.h"
#include "MortalAttributes.h"
#include "MortalMastery.h"
#include "MortalStats.h"
#include "MortalSurvival.h"
#include "MortalAuras.h"
#include "MortalMapPois.h"
#include "MortalEncumbrance.h"
#include "GameObject.h"
#include "Item.h"
#include "Util.h"
#include "MortalStarter.h"
#include "MortalGathering.h"
#include "ZoneRiskHandler.h"
#include "PvPHooks.h"
#include "RegionalBank.h"
#include "CraftingSystem.h"
#include "DynamicEcosystem.h"
#include "TaskBoard.h"
#include "NotorietySystem.h"
#include "BountyBoard.h"
#include "StrongholdHandler.h"
#include "TerritoryControl.h"
#include "CaravanSystem.h"
#include "ContractSystem.h"
#include "SiegeSystem.h"
#include "AdminHooks.h"
#include "LogHooks.h"
#include "ScriptMgr.h"
#include "Spell.h"
#include "DBCStores.h"
#include <ctime>
#include <unordered_map>
#include "Chat.h"
#include "WorldSession.h"
#include "WorldSessionMgr.h"

class mod_mortal_WorldScript : public WorldScript
{
public:
    mod_mortal_WorldScript() : WorldScript("mod_mortal_WorldScript") { }

    void OnStartup() override
    {
        MortalHooks::Load();
        LOG_INFO("server.loading", ">> mod-mortal: Mortal Warcraft Overhaul loaded");
    }

    void OnShutdown() override
    {
        MortalHooks::Unload();
    }

    void OnUpdate(uint32 diff) override
    {
        NotorietySystem::Update(diff);
        MortalSurvival::Update(diff);
        DynamicEcosystem::Update(diff);
        SiegeSystem::Update(diff);

        static uint32 uiTick = 0;
        uiTick += diff;
        if (uiTick >= 2000)
        {
            uiTick = 0;
            for (auto const& [accountId, session] : sWorldSessionMgr->GetAllSessions())
                if (Player* player = session->GetPlayer())
                {
                    NotorietySystem::ExpireFlag(player);
                    MortalAuras::Sync(player);
                    MortalHooks::SendUiSnapshot(player);
                }
        }
    }
};

class mod_mortal_PlayerScript : public PlayerScript
{
public:
    mod_mortal_PlayerScript() : PlayerScript("mod_mortal_PlayerScript") { }

    void OnPlayerLogin(Player* player) override
    {
        MortalMastery::OnLogin(player);
        MortalSurvival::OnLogin(player);
        MortalCombatSkills::OnLogin(player);
        MortalAttributes::OnLogin(player);
        MortalStarter::OnLogin(player);
        MortalGathering::OnLogin(player);
        MortalLevel::OnLogin(player);
        MortalHooks::OnPlayerLogin(player);
        NotorietySystem::OnLogin(player);
        // Talents are dead: Mortal uses mastery trees instead (press N).
        player->SetFreeTalentPoints(0);
        MortalStats::Apply(player);
        MortalAuras::Sync(player);
        MortalMapPois::SendPins(player);
        MortalHooks::SendUiSnapshot(player);
    }

    void OnPlayerAfterUpdateMaxHealth(Player* player, float& value) override
    {
        MortalStats::OnAfterUpdateMaxHealth(player, value);
    }

    void OnPlayerAfterUpdateMaxPower(Player* player, Powers& power, float& value) override
    {
        MortalStats::OnAfterUpdateMaxPower(player, power, value);
    }

    void OnPlayerAfterUpdateAttackPowerAndDamage(Player* player, float& /*level*/,
        float& baseAttPower, float& attPowerMod, float& attPowerMultiplier, bool ranged) override
    {
        MortalStats::OnAfterUpdateAttackPowerAndDamage(player, baseAttPower, attPowerMod,
            attPowerMultiplier, ranged);
    }

    void OnPlayerLootItem(Player* player, Item* item, uint32 /*count*/, ObjectGuid /*lootguid*/) override
    {
        MortalCombatSkills::OnItemLooted(player, item);
    }

    void OnPlayerUpdateGatheringSkill(Player* player, uint32 skill_id, uint32 /*current*/,
        uint32 /*gray*/, uint32 /*green*/, uint32 /*yellow*/, uint32& gain) override
    {
        MortalCombatSkills::OnVanillaGatheringSkill(player, skill_id, gain);
    }

    void OnPlayerUpdateCraftingSkill(Player* player, SkillLineAbilityEntry const* skill,
        uint32 /*current_level*/, uint32& gain) override
    {
        if (skill)
            MortalCombatSkills::OnVanillaCraftingSkill(player, skill->SkillLine, gain);
    }

    bool OnPlayerUpdateFishingSkill(Player* player, int32 /*skill*/, int32 /*zone_skill*/,
        int32 chance, int32 roll) override
    {
        if (roll <= chance)
            MortalCombatSkills::GainSkill(player, MORTAL_SKILL_FISHING, 1);
        return true;
    }

    void OnPlayerLogout(Player* player) override
    {
        MortalAuras::RemoveAll(player);
        MortalHooks::OnPlayerLogout(player);
        MortalMastery::OnLogout(player);
        MortalStats::OnLogout(player);
        MortalSurvival::OnLogout(player);
    }

    // Victim side only. Killer credit (notoriety/bounty/corpse chest) is
    // handled in OnPlayerPVPKill where the real killer is provided —
    // GetVictim() here is the victim's target, not the killer.
    void OnPlayerJustDied(Player* player) override
    {
        MortalHooks::OnPlayerDeath(player, nullptr);
    }

    // PvP kill crediting with a reliable killer (core passes both parties).
    void OnPlayerPVPKill(Player* killer, Player* victim) override
    {
        if (!killer || !victim || killer == victim)
            return;
        PvPHooks::OnPlayerKillPlayer(killer, victim);
        if (PvPHooks::IsInRedZone(victim))
            PvPHooks::HandleLootOnDeath(victim, killer);
    }

    void OnPlayerGiveXP(Player* player, uint32& amount, Unit* victim, uint8 /*xpSource*/) override
    {
        MortalHooks::OnPlayerGiveXP(player, amount, victim);
        amount = 0;
    }

    void OnPlayerLevelChanged(Player* player, uint8 oldLevel) override
    {
        MortalHooks::OnPlayerLevelUp(player);
    }

    // Talents are replaced by Mortal mastery. Zero the core's calculation so
    // no code path (level-up, .reset talents, login) can grant points.
    void OnPlayerCalculateTalentsPoints(Player const* /*player*/, uint32& talentPointsForLevel) override
    {
        talentPointsForLevel = 0;
    }

    void OnPlayerUpdateZone(Player* player, uint32 newZone, uint32 newArea) override
    {
        MortalHooks::OnPlayerEnterZone(player, newZone);
        ZoneRiskHandler::OnZoneChange(player, newZone);
    }

    bool OnPlayerReputationChange(Player* player, uint32 factionId, int32& standing, bool incremental) override
    {
        NotorietySystem::OnReputationChange(player, factionId, standing, incremental);
        return true;
    }

    void OnPlayerSpellCast(Player* player, Spell* spell, bool skipCheck) override
    {
        MortalHooks::OnSpellCast(player, spell, skipCheck);
    }
};

class mod_mortal_UnitScript : public UnitScript
{
public:
    mod_mortal_UnitScript() : UnitScript("mod_mortal_UnitScript") { }

    void OnBeforeRollMeleeOutcomeAgainst(Unit const* attacker, Unit const* victim,
        WeaponAttackType attType, int32& /*attackerMaxSkillValueForLevel*/,
        int32& /*victimMaxSkillValueForLevel*/, int32& attackerWeaponSkill,
        int32& victimDefenseSkill, int32& crit_chance, int32& /*miss_chance*/,
        int32& dodge_chance, int32& /*parry_chance*/, int32& /*block_chance*/) override
    {
        MortalStats::OnBeforeRollMeleeOutcomeAgainst(attacker, victim, attType,
            attackerWeaponSkill, victimDefenseSkill, crit_chance, dodge_chance);
    }

    void ModifyMeleeDamage(Unit* target, Unit* attacker, uint32& damage) override
    {
        if (attacker && attacker->IsPlayer())
        {
            uint32 warlord = MortalMastery::GetInvested(attacker->ToPlayer(), MASTERY_WARLORD);
            if (warlord)
                damage = damage * (100 + warlord) / 100;
        }

        if (!target || !target->IsPlayer())
            return;

        Player* player = target->ToPlayer();
        MortalCombatSkills::OnMeleeDamageTaken(player);

        // Armor mastery: up to 20% physical mitigation at 100 skill.
        uint32 skill = MortalStats::GetArmorMasterySkill(player);
        uint32 value = MortalCombatSkills::GetSkillValue(player, skill);
        if (value > 0)
            damage = damage * (500 - std::min<uint32>(value, 500)) / 500;

        // Guardian mastery: 1% mitigation per point.
        uint32 guardian = MortalMastery::GetInvested(player, MASTERY_GUARDIAN);
        if (guardian)
            damage = damage * (100 - std::min<uint32>(guardian, 100)) / 100;
    }

};

class MortalLogScript : public GameObjectScript
{
public:
    MortalLogScript() : GameObjectScript("MortalLogScript") { }

    bool OnGossipHello(Player* player, GameObject* go) override
    {
        if (go->GetEntry() != 500001)
            return false;

        uint32 count = urand(1, 3);
        if (!player->AddItem(900000, count))
        {
            ChatHandler(player->GetSession()).SendSysMessage("Your bags are full.");
            return true;
        }

        MortalCombatSkills::GainSkill(player, MORTAL_SKILL_LUMBERJACKING, 1);
        MortalCombatSkills::GainSkill(player, MORTAL_SKILL_MATERIAL_LORE, 1);
        ChatHandler(player->GetSession()).SendSysMessage(
            "You gather " + std::to_string(count) + " Rough Wood.");

        if (urand(0, 99) < 10)
        {
            uint32 book = 900010 + urand(0, 3);
            if (player->AddItem(book, 1))
                ChatHandler(player->GetSession()).SendSysMessage(
                    "A hidden tome falls out of the log!");
        }

        go->SetLootState(GO_JUST_DEACTIVATED);
        go->SetRespawnTime(120);
        return true;
    }
};

class MortalBookScript : public ItemScript
{
public:
    MortalBookScript() : ItemScript("MortalBookScript") { }

    bool OnUse(Player* player, Item* item, SpellCastTargets const& /*targets*/) override
    {
        uint32 spellId = 0;
        switch (item->GetEntry())
        {
            case 900010: spellId = 133;  break; // Fireball
            case 900011: spellId = 116;  break; // Frostbolt
            case 900012: spellId = 686;  break; // Shadow Bolt
            case 900013: spellId = 5185; break; // Healing Touch
            default: return false;
        }

        if (player->HasSpell(spellId))
        {
            ChatHandler(player->GetSession()).SendSysMessage("You already know this spell.");
            return true;
        }

        player->learnSpell(spellId, false);
        uint32 count = 1;
        player->DestroyItemCount(item, count, true);
        ChatHandler(player->GetSession()).SendSysMessage("You learn a new spell from the tome.");
        return true;
    }
};

class mod_mortal_AllCreatureScript : public AllCreatureScript
{
public:
    mod_mortal_AllCreatureScript() : AllCreatureScript("mod_mortal_AllCreatureScript") { }

    void OnAllCreatureUpdate(Creature* creature, uint32 diff) override
    {
        DynamicEcosystem::OnCreatureUpdate(creature, diff);
    }
};

void AddSC_mod_mortal();

void AddSC_mod_mortal_commands();

void Addmod_mortalScripts()
{
    AddSC_mod_mortal();
}

void AddSC_mod_mortal()
{
    // Register scripts only. DB-backed system loads happen in WorldScript::OnStartup,
    // after the world database pool has been opened.
    new mod_mortal_WorldScript();
    new mod_mortal_PlayerScript();
    new mod_mortal_UnitScript();
    new MortalLogScript();
    new MortalBookScript();
    new mod_mortal_AllCreatureScript();
    AddSC_mod_mortal_commands();
}

void MortalHooks::Load()
{
    LOG_INFO("module", "mod-mortal: Loading Mortal Warcraft Overhaul systems");
    MortalLevel::Load();
    MortalSurvival::Load();
    MortalAttributes::Load();
    MortalMastery::Load();
    MortalAuras::Load();
    MortalMapPois::Load();
    ZoneRiskHandler::Load();
    RegionalBank::Load();
    CraftingSystem::Load();
    DynamicEcosystem::Load();
    TaskBoard::Load();
    NotorietySystem::Load();
    BountyBoard::Load();
    StrongholdHandler::Load();
    TerritoryControl::Load();
    CaravanSystem::Load();
    ContractSystem::Load();
    SiegeSystem::Load();
    AdminHooks::Load();
    LogHooks::Load();
}

void MortalHooks::Unload()
{
    MortalAuras::Unload();
    MortalMastery::Unload();
    MortalSurvival::Unload();
}

static void SendAddon(Player* player, std::string const& prefix, std::string const& message)
{
    WorldPacket data;
    std::string text = prefix + "\t" + message;
    ChatHandler::BuildChatPacket(data, CHAT_MSG_WHISPER, LANG_ADDON, player, player, text);
    player->SendDirectMessage(&data);
}

void MortalHooks::SendAddonMessage(Player* player, std::string const& prefix, std::string const& message)
{
    SendAddon(player, prefix, message);
}

struct GuildCounts
{
    uint32 strongholds = 0;
    uint32 influence = 0;
    uint32 updated = 0;
};

static std::unordered_map<uint32, GuildCounts> s_guildCounts;

static void GetGuildCounts(uint32 guildId, uint32& strongholds, uint32& influence)
{
    uint32 now = uint32(time(nullptr));
    GuildCounts& counts = s_guildCounts[guildId];
    if (counts.updated == 0 || now - counts.updated >= 30)
    {
        CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_STRONGHOLD_COUNT);
        stmt->SetData(0, guildId);
        PreparedQueryResult result = CharacterDatabase.Query(stmt);
        counts.strongholds = result ? result->Fetch()[0].Get<uint32>() : 0;

        stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_TCP_COUNT);
        stmt->SetData(0, guildId);
        result = CharacterDatabase.Query(stmt);
        counts.influence = result ? result->Fetch()[0].Get<uint32>() : 0;
        counts.updated = now;
    }
    strongholds = counts.strongholds;
    influence = counts.influence;
}

void MortalHooks::SendUiSnapshot(Player* player)
{
    // Refresh spec-84 mana regen (core UpdateManaRegen overwrites it).
    MortalStats::ApplyManaRegen(player);

    std::string skills;
    for (uint32 i = 0; i < MORTAL_SKILL_COUNT; ++i)
    {
        if (!skills.empty())
            skills += ",";
        skills += std::to_string(i) + "=" + std::to_string(MortalCombatSkills::GetSkillValue(player, i));
    }

    uint32 level = MortalLevel::GetDerivedLevel(player);
    uint32 attrTotal = MortalAttributes::GetTotalAttributes(player);
    uint32 str = MortalAttributes::GetAttributePoints(player, 0);
    uint32 agi = MortalAttributes::GetAttributePoints(player, 1);
    uint32 sta = MortalAttributes::GetAttributePoints(player, 2);
    uint32 intel = MortalAttributes::GetAttributePoints(player, 3);
    uint32 spi = MortalAttributes::GetAttributePoints(player, 4);
    int32 notoriety = NotorietySystem::GetNotoriety(player);
    // Gold -> copper in 64-bit, clamped: the addon takes a uint32 copper value.
    uint64 bountyCopper64 = static_cast<uint64>(BountyBoard::GetBountyOnPlayer(player)) * 10000;
    uint32 bountyCopper = bountyCopper64 > std::numeric_limits<uint32>::max()
        ? std::numeric_limits<uint32>::max() : static_cast<uint32>(bountyCopper64);
    uint32 hunger = MortalSurvival::GetHunger(player);
    uint32 weight = MortalEncumbrance::GetWeight(player);
    uint32 maxWeight = MortalEncumbrance::GetMaxWeight(player);
    int32 temperature = MortalSurvival::GetTemperature(player);
    uint32 strongholds = 0, influence = 0;
    if (uint32 guildId = player->GetGuildId())
        GetGuildCounts(guildId, strongholds, influence);

    SendAddon(player, "MORTAL_PACKET",
              "STATS:" + std::to_string(level) + ":" + std::to_string(attrTotal) + ":" + skills +
                  ":" + std::to_string(str) + ":" + std::to_string(agi) + ":" + std::to_string(sta) +
                  ":" + std::to_string(intel) + ":" + std::to_string(spi) +
                  ":" + std::to_string(hunger) + ":" + std::to_string(weight) + ":" +
                  std::to_string(maxWeight) + ":" + std::to_string(temperature) + ":" +
                  std::to_string(influence) + ":" + std::to_string(strongholds) +
                  ":0:0:0:0:" + std::to_string(notoriety) + ":" + std::to_string(bountyCopper));

    uint32 risk = ZoneRiskHandler::GetRiskTierForPlayer(player);
    std::string zoneType = risk >= 2 ? "red" : risk == 1 ? "yellow" : "green";
    SendAddon(player, "MORTAL_PACKET", "ZONE_TYPE:" + zoneType + ":server:server");
    SendAddon(player, "MORTAL_RISK_ZONE",
              std::to_string(risk) + ":" + std::to_string(player->GetZoneId()) + ":server");

    SendAddon(player, "MORTAL_PACKET", "HUNGER:" + std::to_string(hunger));
    SendAddon(player, "MORTAL_PACKET", "ENCUMBRANCE:" + std::to_string(weight) + ":" +
        std::to_string(maxWeight) + ":" + (weight > maxWeight ? "1" : "0"));

    // Mortal advancement: mastery replaces talents; pool is spent on attributes.
    uint32 earned = MortalMastery::GetEarnedPoints(player);
    SendAddon(player, "MORTAL_PACKET", "MASTERY:" + std::to_string(earned) + ":" +
        std::to_string(MortalMastery::GetInvested(player, MASTERY_WARLORD)) + ":" +
        std::to_string(MortalMastery::GetInvested(player, MASTERY_GUARDIAN)) + ":" +
        std::to_string(MortalMastery::GetInvested(player, MASTERY_EXPLORER)));
    SendAddon(player, "MORTAL_PACKET", "ATTR_POOL:" + std::to_string(MortalMastery::GetAttrPool(player)));

    uint32 crimeTier = notoriety >= 500 ? 4 : notoriety >= 300 ? 3 : notoriety >= 100 ? 2 : notoriety > 0 ? 1 : 0;
    uint32 flagSeconds = NotorietySystem::GetCriminalFlagDuration(player);
    uint32 flagUntil = flagSeconds ? static_cast<uint32>(time(nullptr)) + flagSeconds : 0;
    SendAddon(player, "MORTAL_PACKET",
              "CRIME_STATUS:" + std::to_string(crimeTier) + ":" + std::to_string(flagUntil) + ":" + std::to_string(bountyCopper));
}

void MortalHooks::OnPlayerLogin(Player* player)
{
    LOG_DEBUG("module", "mod-mortal: Player {} logged in", player->GetName());
    AdminHooks::OnPlayerLogin(player);
}

void MortalHooks::OnPlayerLogout(Player* player)
{
    LOG_DEBUG("module", "mod-mortal: Player {} logged out", player->GetName());
    RegionalBank::OnPlayerLogout(player);
}

void MortalHooks::OnPlayerDeath(Player* player, Unit* /*killer*/)
{
    // Victim-side bookkeeping only (logging). Killer crediting lives in
    // OnPlayerPVPKill; calling PvPHooks::OnDeath here as well would
    // double-apply notoriety/bounty/loot.
    LOG_DEBUG("module", "mod-mortal: Player {} died", player->GetName());
}

void MortalHooks::OnPlayerEnterZone(Player* player, uint32 zoneId)
{
    LOG_DEBUG("module", "mod-mortal: Player {} entered zone {}", player->GetName(), zoneId);
    MortalMapPois::SendPins(player);
}

void MortalHooks::OnPlayerGiveXP(Player* player, uint32 amount, Unit* victim)
{
    if (victim)
        MortalCombatSkills::OnCombatKill(player, victim);
}

void MortalHooks::OnPlayerLevelUp(Player* player)
{
    LOG_DEBUG("module", "mod-mortal: Player {} leveled to {}", player->GetName(), uint32(player->GetLevel()));
}

void MortalHooks::OnCreatureDeath(Creature* creature, Unit* killer)
{
    LOG_DEBUG("module", "mod-mortal: Creature {} died", creature->GetEntry());
}

void MortalHooks::OnSpellCast(Player* player, Spell* spell, bool skipCheck)
{
    if (!spell || !spell->m_spellInfo || skipCheck)
        return;

    SpellInfo const* info = spell->m_spellInfo;
    if (info->HasAttribute(SPELL_ATTR0_PASSIVE))
        return;

    if (info->HasAura(SPELL_AURA_MOUNTED))
        MortalCombatSkills::GainSkill(player, MORTAL_SKILL_RIDING, 1);

    if (info->HasAura(SPELL_AURA_MOD_REGEN))
        MortalSurvival::RestoreHunger(player, 20);
    else if (info->HasAura(SPELL_AURA_MOD_POWER_REGEN))
        MortalSurvival::RestoreHunger(player, 10);

    // Magic skills grow from casting; physical schools do not map to one.
    SpellSchoolMask mask = info->GetSchoolMask();
    for (uint32 school = 0; school < MAX_SPELL_SCHOOL; ++school)
    {
        if (mask & (1 << school))
        {
            MortalCombatSkills::OnSpellCastSuccess(player, school);
            break;
        }
    }
}

uint32 MortalHooks::GetMortalDerivedLevel(Player* player)
{
    return MortalLevel::GetDerivedLevel(player);
}

uint32 MortalHooks::GetMortalSkillValue(Player* player, uint32 skillId)
{
    return MortalCombatSkills::GetSkillValue(player, skillId);
}

void MortalHooks::SetMortalSkillValue(Player* player, uint32 skillId, uint32 value)
{
    MortalCombatSkills::SetSkillValue(player, skillId, value);
}

void MortalHooks::GainMortalSkill(Player* player, uint32 skillId, uint32 amount)
{
    MortalCombatSkills::GainSkill(player, skillId, amount);
}

bool MortalHooks::IsAllowedArea(uint32 zoneId)
{
    return ZoneRiskHandler::IsAllowedZone(zoneId);
}

uint32 MortalHooks::GetZoneRiskTier(uint32 zoneId)
{
    return ZoneRiskHandler::GetRiskTier(zoneId);
}
