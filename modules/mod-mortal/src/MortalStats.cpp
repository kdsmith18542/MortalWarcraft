#include "MortalStats.h"
#include "MortalAttributes.h"
#include "MortalCombatSkills.h"
#include "MortalMastery.h"
#include "Log.h"
#include <unordered_map>
#include <cmath>

// Base spell power we added per player, so re-applying stats removes the old
// value instead of stacking. Gear/enchant spell power is untouched.
static std::unordered_map<uint32, int32> s_appliedSpellPower;

void MortalStats::Apply(Player* player)
{
    if (!MortalAttributes::IsLoaded(player))
        return;

    player->SetCreateStat(STAT_STRENGTH, float(MortalAttributes::GetAttributePoints(player, 0)));
    player->SetCreateStat(STAT_AGILITY, float(MortalAttributes::GetAttributePoints(player, 1)));
    player->SetCreateStat(STAT_STAMINA, float(MortalAttributes::GetAttributePoints(player, 2)));
    player->SetCreateStat(STAT_INTELLECT, float(MortalAttributes::GetAttributePoints(player, 3)));
    player->SetCreateStat(STAT_SPIRIT, float(MortalAttributes::GetAttributePoints(player, 4)));

    // Baseline resources from spec 84; the update hooks below replace the
    // vanilla class formulas with 50 + STA*10 and 100 + INT*10.
    player->SetCreateHealth(50);
    if (player->GetCreatePowers(POWER_MANA) > 0)
        player->SetCreateMana(100);

    player->UpdateAllStats();
    ApplySpellPower(player);
    ApplyManaRegen(player);
}

void MortalStats::ApplyManaRegen(Player* player)
{
    if (!MortalAttributes::IsLoaded(player))
        return;
    if (player->GetCreatePowers(POWER_MANA) == 0)
        return;

    // Spec 84: (2.0 + SPI*0.1) per second, 0.3x while recently casting.
    // The core stores this field in mana-per-second units.
    float spirit = float(player->GetStat(STAT_SPIRIT));
    float normal = 2.0f + spirit * 0.1f;
    player->SetFloatValue(UNIT_FIELD_POWER_REGEN_FLAT_MODIFIER, normal);
    player->SetFloatValue(UNIT_FIELD_POWER_REGEN_INTERRUPTED_FLAT_MODIFIER, normal * 0.3f);
}

void MortalStats::OnLogout(Player* player)
{
    s_appliedSpellPower.erase(player->GetGUID().GetCounter());
}

void MortalStats::OnAfterUpdateMaxHealth(Player* player, float& value)
{
    if (!MortalAttributes::IsLoaded(player))
        return;

    float stamina = float(player->GetStat(STAT_STAMINA));
    float gear = player->GetModifierValue(UNIT_MOD_HEALTH, TOTAL_VALUE);
    float pct = player->GetModifierValue(UNIT_MOD_HEALTH, TOTAL_PCT);
    value = (50.0f + stamina * 10.0f + gear) * pct;
}

void MortalStats::OnAfterUpdateMaxPower(Player* player, Powers& power, float& value)
{
    if (power != POWER_MANA || !MortalAttributes::IsLoaded(player))
        return;
    if (player->GetCreatePowers(POWER_MANA) == 0)
        return;

    float intellect = float(player->GetStat(STAT_INTELLECT));
    UnitMods unitMod = UnitMods(static_cast<uint16>(UNIT_MOD_POWER_START) + power);
    float gear = player->GetModifierValue(unitMod, TOTAL_VALUE);
    float pct = player->GetModifierValue(unitMod, TOTAL_PCT);
    value = (100.0f + intellect * 10.0f + gear) * pct;
}

void MortalStats::OnAfterUpdateAttackPowerAndDamage(Player* player, float& baseAttPower,
    float& /*attPowerMod*/, float& /*attPowerMultiplier*/, bool ranged)
{
    if (!MortalAttributes::IsLoaded(player))
        return;

    baseAttPower = float(GetSpecAP(player, ranged));
}

void MortalStats::OnBeforeRollMeleeOutcomeAgainst(Unit const* attacker, Unit const* victim,
    WeaponAttackType attType, int32& attackerWeaponSkill, int32& victimDefenseSkill,
    int32& critChance, int32& dodgeChance)
{
    if (attacker && attacker->IsPlayer())
    {
        Player* player = const_cast<Player*>(attacker->ToPlayer());
        uint32 skill = MortalCombatSkills::GetActiveWeaponSkill(player, attType == RANGED_ATTACK);
        if (skill < MORTAL_SKILL_COUNT)
        {
            uint32 value = MortalCombatSkills::GetSkillValue(player, skill);
            attackerWeaponSkill += int32(value / 5);
            critChance += int32(value / 50);
            critChance += int32(MortalMastery::GetInvested(player, MASTERY_WARLORD) / 2);
        }
    }

    if (victim && victim->IsPlayer())
    {
        Player* victimPlayer = const_cast<Player*>(victim->ToPlayer());
        uint32 defense = MortalCombatSkills::GetSkillValue(victimPlayer, MORTAL_SKILL_DEFENSE);
        victimDefenseSkill += int32(defense / 5);
        dodgeChance += int32(MortalMastery::GetInvested(victimPlayer, MASTERY_EXPLORER) / 2);
    }
}

uint32 MortalStats::GetArmorMasterySkill(Player* player)
{
    if (Item* chest = player->GetItemByPos(INVENTORY_SLOT_BAG_0, EQUIPMENT_SLOT_CHEST))
    {
        switch (chest->GetTemplate()->SubClass)
        {
            case ITEM_SUBCLASS_ARMOR_CLOTH:   return MORTAL_SKILL_ARMOR_CLOTH;
            case ITEM_SUBCLASS_ARMOR_LEATHER: return MORTAL_SKILL_ARMOR_LEATHER;
            case ITEM_SUBCLASS_ARMOR_MAIL:    return MORTAL_SKILL_ARMOR_MAIL;
            case ITEM_SUBCLASS_ARMOR_PLATE:   return MORTAL_SKILL_ARMOR_PLATE;
            default: break;
        }
    }

    uint32 best = MORTAL_SKILL_ARMOR_CLOTH;
    uint32 bestValue = MortalCombatSkills::GetSkillValue(player, best);
    for (uint32 skill = MORTAL_SKILL_ARMOR_LEATHER; skill <= MORTAL_SKILL_ARMOR_PLATE; ++skill)
    {
        uint32 value = MortalCombatSkills::GetSkillValue(player, skill);
        if (value > bestValue)
        {
            best = skill;
            bestValue = value;
        }
    }
    return best;
}

uint32 MortalStats::GetSpecAP(Player* player, bool ranged)
{
    float strength = float(player->GetStat(STAT_STRENGTH));
    float agility = float(player->GetStat(STAT_AGILITY));

    uint32 skill = MortalCombatSkills::GetActiveWeaponSkill(player, ranged);
    float skillBonus = skill < MORTAL_SKILL_COUNT
        ? float(MortalCombatSkills::GetSkillValue(player, skill)) / 5.0f
        : 0.0f;

    float ap = ranged
        ? (2.0f * agility + 0.5f * strength + skillBonus)
        : (2.0f * strength + 0.5f * agility + skillBonus);

    return uint32(std::max(0.0f, ap));
}

uint32 MortalStats::GetSpecSP(Player* player)
{
    float intellect = float(player->GetStat(STAT_INTELLECT));
    float spirit = float(player->GetStat(STAT_SPIRIT));
    float skillBonus = float(BestMagicSkill(player)) / 5.0f;

    float sp = 2.0f * intellect + 0.5f * spirit + skillBonus;
    return uint32(std::max(0.0f, sp));
}

uint32 MortalStats::BestMagicSkill(Player* player)
{
    uint32 best = 0;
    for (uint32 skill = MORTAL_SKILL_MAGIC_ARCANE; skill <= MORTAL_SKILL_MAGIC_SHADOW; ++skill)
        best = std::max(best, MortalCombatSkills::GetSkillValue(player, skill));
    return best;
}

void MortalStats::ApplySpellPower(Player* player)
{
    int32 target = int32(GetSpecSP(player));
    int32& applied = s_appliedSpellPower[player->GetGUID().GetCounter()];

    if (applied > 0)
        player->ApplySpellPowerBonus(applied, false);
    if (target > 0)
        player->ApplySpellPowerBonus(target, true);
    applied = target;
}
