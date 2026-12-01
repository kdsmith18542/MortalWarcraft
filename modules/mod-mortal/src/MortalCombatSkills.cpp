#include "MortalCombatSkills.h"
#include "MortalLevel.h"
#include "Player.h"
#include "DatabaseEnv.h"
#include "ObjectMgr.h"
#include "Creature.h"
#include "Item.h"
#include "WorldSession.h"
#include <unordered_map>
#include <ctime>

struct SkillEntry
{
    uint32 value;
    uint32 maxValue;
    uint32 state;
};

static std::unordered_map<uint32, std::unordered_map<uint32, SkillEntry>> s_playerSkills;

static const uint32 s_skillMaxValues[MORTAL_SKILL_COUNT] =
{
    100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    100, 100,
};

void MortalCombatSkills::Load()
{
    LOG_INFO("module", ">> mod-mortal: MortalCombatSkills system loaded");
    LOG_INFO("module", ">> mod-mortal: {} skills registered", MORTAL_SKILL_COUNT);
}

void MortalCombatSkills::Unload()
{
    s_playerSkills.clear();
}

void MortalCombatSkills::OnLogin(Player* player)
{
    LoadSkillsFromDB(player);
}

uint32 MortalCombatSkills::GetSkillValue(Player* player, uint32 skillId)
{
    if (skillId >= MORTAL_SKILL_COUNT)
        return 0;

    auto& playerMap = s_playerSkills[player->GetGUID().GetCounter()];
    auto it = playerMap.find(skillId);
    if (it != playerMap.end())
        return it->second.value;
    return 0;
}

void MortalCombatSkills::SetSkillValue(Player* player, uint32 skillId, uint32 value)
{
    if (skillId >= MORTAL_SKILL_COUNT)
        return;

    uint32 maxVal = GetMaxSkillValue(skillId);
    if (value > maxVal)
        value = maxVal;

    auto& entry = s_playerSkills[player->GetGUID().GetCounter()][skillId];
    entry.value = value;
    entry.maxValue = maxVal;
    entry.state = 0;

    SaveSkillToDB(player, skillId);
    MortalLevel::OnSkillGain(player, skillId, value);
}

void MortalCombatSkills::GainSkill(Player* player, uint32 skillId, uint32 amount)
{
    if (skillId >= MORTAL_SKILL_COUNT || amount == 0)
        return;

    uint32 currentValue = GetSkillValue(player, skillId);
    uint32 maxVal = GetMaxSkillValue(skillId);
    if (currentValue >= maxVal)
        return;

    uint32 newValue = std::min(currentValue + amount, maxVal);
    SetSkillValue(player, skillId, newValue);
}

void MortalCombatSkills::OnCombatKill(Player* player, Unit* victim)
{
    if (!victim || !victim->IsCreature())
        return;

    uint32 skillGain = victim->GetLevel() > player->GetLevel() ? 2 : 1;

    // Collapse vanilla weapon subclasses into the four Mortal weapon
    // masteries. Wands/fishing poles/misc give no weapon skill (casters gain
    // a magic skill from the spell hook instead).
    uint32 weaponSkill = GetActiveWeaponSkill(player, false);
    if (weaponSkill < MORTAL_SKILL_COUNT)
        GainSkill(player, weaponSkill, skillGain);
    // Half rate, rounded up so every kill still grants at least 1 Defense.
    GainSkill(player, MORTAL_SKILL_DEFENSE, (skillGain + 1) / 2);
}

void MortalCombatSkills::OnWeaponSwing(Player* player, uint32 weaponSkillId)
{
    GainSkill(player, weaponSkillId, 1);
}

static std::unordered_map<uint32, uint32> s_lastDefenseGain;

void MortalCombatSkills::OnMeleeDamageTaken(Player* player)
{
    uint32 guid = player->GetGUID().GetCounter();
    uint32 now = uint32(time(nullptr));
    auto it = s_lastDefenseGain.find(guid);
    if (it != s_lastDefenseGain.end() && now - it->second < 2)
        return;
    s_lastDefenseGain[guid] = now;
    GainSkill(player, MORTAL_SKILL_DEFENSE, 1);
}

void MortalCombatSkills::OnDamageTaken(Player* player, uint32 amount)
{
    if (amount > 0)
        GainSkill(player, MORTAL_SKILL_DEFENSE, 1);
}

void MortalCombatSkills::OnSpellCastSuccess(Player* player, uint32 spellSchool)
{
    uint32 magicSkillId;
    switch (spellSchool)
    {
        case SPELL_SCHOOL_ARCANE: magicSkillId = MORTAL_SKILL_MAGIC_ARCANE; break;
        case SPELL_SCHOOL_FIRE:   magicSkillId = MORTAL_SKILL_MAGIC_FIRE; break;
        case SPELL_SCHOOL_FROST:  magicSkillId = MORTAL_SKILL_MAGIC_FROST; break;
        case SPELL_SCHOOL_SHADOW: magicSkillId = MORTAL_SKILL_MAGIC_SHADOW; break;
        default: return;
    }
    GainSkill(player, magicSkillId, 1);
}

void MortalCombatSkills::OnVanillaGatheringSkill(Player* player, uint32 vanillaSkillId, uint32 gain)
{
    if (gain == 0)
        return;

    bool mapped = false;
    switch (vanillaSkillId)
    {
        case SKILL_MINING:     GainSkill(player, MORTAL_SKILL_MINING, gain); mapped = true; break;
        case SKILL_HERBALISM:  GainSkill(player, MORTAL_SKILL_HERBALISM, gain); mapped = true; break;
        case SKILL_SKINNING:   GainSkill(player, MORTAL_SKILL_SKINNING, gain); mapped = true; break;
        case SKILL_FISHING:    GainSkill(player, MORTAL_SKILL_FISHING, gain); mapped = true; break;
        default: break;
    }
    if (mapped)
        GainSkill(player, MORTAL_SKILL_MATERIAL_LORE, 1);
}

void MortalCombatSkills::OnVanillaCraftingSkill(Player* player, uint32 vanillaSkillId, uint32 gain)
{
    if (gain == 0)
        return;

    switch (vanillaSkillId)
    {
        case SKILL_BLACKSMITHING:  GainSkill(player, MORTAL_SKILL_BLACKSMITHING, gain); break;
        case SKILL_LEATHERWORKING: GainSkill(player, MORTAL_SKILL_LEATHERWORKING, gain); break;
        case SKILL_ALCHEMY:        GainSkill(player, MORTAL_SKILL_ALCHEMY, gain); break;
        default: break;
    }
}

uint32 MortalCombatSkills::GetMaxSkillValue(uint32 skillId)
{
    if (skillId >= MORTAL_SKILL_COUNT) return 0;
    return s_skillMaxValues[skillId];
}

void MortalCombatSkills::SaveSkillToDB(Player* player, uint32 skillId)
{
    uint32 guid = player->GetGUID().GetCounter();
    auto& entry = s_playerSkills[guid][skillId];

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_REP_MORTAL_SKILL);
    stmt->SetData(0, guid);
    stmt->SetData(1, skillId);
    stmt->SetData(2, entry.value);
    stmt->SetData(3, entry.maxValue);
    stmt->SetData(4, entry.state);
    CharacterDatabase.Execute(stmt);
}

void MortalCombatSkills::LoadSkillsFromDB(Player* player)
{
    uint32 guid = player->GetGUID().GetCounter();

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_ALL_SKILLS);
    stmt->SetData(0, guid);
    PreparedQueryResult result = CharacterDatabase.Query(stmt);

    if (result)
    {
        do
        {
            Field* fields = result->Fetch();
            uint32 skillId = fields[0].Get<uint32>();
            uint32 value = fields[1].Get<uint32>();
            uint32 maxValue = fields[2].Get<uint32>();
            uint32 state = fields[3].Get<uint32>();
            s_playerSkills[guid][skillId] = { value, maxValue, state };
        } while (result->NextRow());
    }

    for (uint32 i = 0; i < MORTAL_SKILL_COUNT; ++i)
        if (s_playerSkills[guid].find(i) == s_playerSkills[guid].end())
            s_playerSkills[guid][i] = { 0, s_skillMaxValues[i], 0 };
}

uint32 MortalCombatSkills::GetWeaponSkillForSubclass(uint32 subclass)
{
    switch (subclass)
    {
        case ITEM_SUBCLASS_WEAPON_SWORD:
        case ITEM_SUBCLASS_WEAPON_SWORD2:
        case ITEM_SUBCLASS_WEAPON_DAGGER:
        case ITEM_SUBCLASS_WEAPON_FIST:
            return MORTAL_SKILL_SWORDS;
        case ITEM_SUBCLASS_WEAPON_AXE:
        case ITEM_SUBCLASS_WEAPON_AXE2:
            return MORTAL_SKILL_AXES;
        case ITEM_SUBCLASS_WEAPON_MACE:
        case ITEM_SUBCLASS_WEAPON_MACE2:
            return MORTAL_SKILL_MACES;
        case ITEM_SUBCLASS_WEAPON_POLEARM:
        case ITEM_SUBCLASS_WEAPON_SPEAR:
        case ITEM_SUBCLASS_WEAPON_STAFF:
            return MORTAL_SKILL_SPEARS;
        case ITEM_SUBCLASS_WEAPON_BOW:
        case ITEM_SUBCLASS_WEAPON_THROWN:
            return MORTAL_SKILL_BOWS;
        case ITEM_SUBCLASS_WEAPON_CROSSBOW:
        case ITEM_SUBCLASS_WEAPON_GUN:
            return MORTAL_SKILL_CROSSBOWS;
        default:
            return MORTAL_SKILL_COUNT;
    }
}

uint32 MortalCombatSkills::GetActiveWeaponSkill(Player* player, bool ranged)
{
    uint16 slot = ranged ? EQUIPMENT_SLOT_RANGED : EQUIPMENT_SLOT_MAINHAND;
    if (Item* item = player->GetItemByPos(INVENTORY_SLOT_BAG_0, slot))
        return GetWeaponSkillForSubclass(item->GetTemplate()->SubClass);
    return MORTAL_SKILL_COUNT;
}

static std::unordered_map<uint32, uint32> s_lastEncumbranceGain;

void MortalCombatSkills::OnItemLooted(Player* player, Item* item)
{
    if (item && item->GetEntry() == 900000)
    {
        GainSkill(player, MORTAL_SKILL_LUMBERJACKING, 1);
        GainSkill(player, MORTAL_SKILL_MATERIAL_LORE, 1);
    }

    uint32 guid = player->GetGUID().GetCounter();
    uint32 now = uint32(time(nullptr));
    auto it = s_lastEncumbranceGain.find(guid);
    if (it != s_lastEncumbranceGain.end() && now - it->second < 2)
        return;
    s_lastEncumbranceGain[guid] = now;
    GainSkill(player, MORTAL_SKILL_ENCUMBRANCE, 1);
}
