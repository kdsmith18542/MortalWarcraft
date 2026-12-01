#ifndef MORTAL_STATS_H
#define MORTAL_STATS_H

#include "Common.h"
#include "Player.h"
#include "Unit.h"

// Spec 84 derived-stat engine. Mortal attributes replace the class base
// stats; gear still adds on top through the normal item/aura modifiers.
// HP/mana/AP/SP are overridden to the Mortal formulas so class tables do not
// leak back in.
class MortalStats
{
public:
    static void Apply(Player* player);
    static void ApplyManaRegen(Player* player);
    static void OnLogout(Player* player);

    static void OnAfterUpdateMaxHealth(Player* player, float& value);
    static void OnAfterUpdateMaxPower(Player* player, Powers& power, float& value);
    static void OnAfterUpdateAttackPowerAndDamage(Player* player, float& baseAttPower,
        float& attPowerMod, float& attPowerMultiplier, bool ranged);
    static void OnBeforeRollMeleeOutcomeAgainst(Unit const* attacker, Unit const* victim,
        WeaponAttackType attType, int32& attackerWeaponSkill, int32& victimDefenseSkill,
        int32& critChance, int32& dodgeChance);

    static uint32 GetArmorMasterySkill(Player* player);
    static uint32 GetSpecAP(Player* player, bool ranged);
    static uint32 GetSpecSP(Player* player);

private:
    static void ApplySpellPower(Player* player);
    static uint32 BestMagicSkill(Player* player);
};

#endif
