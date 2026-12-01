#include "MortalAuras.h"
#include "Player.h"
#include "Log.h"
#include "SpellMgr.h"
#include "MortalSurvival.h"
#include "MortalEncumbrance.h"
#include "NotorietySystem.h"
#include <iterator>
#include <unordered_map>

namespace
{
uint32 const HUNGER_AURAS[] =
{
    90020, // Peckish
    90021, // Hungry
    90022, // Famished
    90023, // Starving
    90024, // Emaciated
    90025, // Death
};

uint32 const ENCUMBRANCE_AURAS[] =
{
    90030, // Light
    90031, // Medium
    90032, // Heavy
    90033, // Overloaded
    90034, // Immobile
};

struct AppliedTiers
{
    uint32 hunger = 0;
    uint32 encumbrance = 0;
    bool criminal = false;
};

std::unordered_map<uint32, AppliedTiers> s_applied;

bool SpellExists(uint32 spellId)
{
    return sSpellMgr->GetSpellInfo(spellId) != nullptr;
}
}

void MortalAuras::Load()
{
    LOG_INFO("module", ">> mod-mortal: MortalAuras loaded");
}

void MortalAuras::Unload()
{
    s_applied.clear();
}

uint32 MortalAuras::HungerAura(uint8 hunger)
{
    if (hunger == 0)
        return 90025;
    if (hunger < 10)
        return 90024;
    if (hunger < 20)
        return 90023;
    if (hunger < 40)
        return 90022;
    if (hunger < 60)
        return 90021;
    if (hunger < 80)
        return 90020;
    return 0;
}

uint32 MortalAuras::EncumbranceAura(Player* player)
{
    uint32 weight = MortalEncumbrance::GetWeight(player);
    uint32 maxWeight = MortalEncumbrance::GetMaxWeight(player);
    if (!maxWeight)
        return 0;

    float ratio = float(weight) / float(maxWeight);
    if (ratio < 0.50f)
        return 0;
    if (ratio < 0.75f)
        return 90030;
    if (ratio < 1.00f)
        return 90031;
    if (ratio < 1.25f)
        return 90032;
    if (ratio < 1.50f)
        return 90033;
    return 90034;
}

void MortalAuras::SwapTier(Player* player, uint32 desired, uint32 const* group,
                           size_t count, uint32& applied)
{
    if (desired == applied && (!desired || player->HasAura(desired)))
        return;

    for (size_t i = 0; i < count; ++i)
        if (player->HasAura(group[i]))
            player->RemoveAurasDueToSpell(group[i]);

    if (desired && SpellExists(desired))
        player->AddAura(desired, player);

    applied = desired;
}

void MortalAuras::Sync(Player* player)
{
    if (!player || !player->IsInWorld())
        return;

    AppliedTiers& tiers = s_applied[player->GetGUID().GetCounter()];

    if (!player->IsAlive())
    {
        // Auras drop on death; resync when the player is alive again.
        tiers = AppliedTiers{};
        return;
    }

    SwapTier(player, HungerAura(MortalSurvival::GetHunger(player)), HUNGER_AURAS,
             std::size(HUNGER_AURAS), tiers.hunger);
    SwapTier(player, EncumbranceAura(player), ENCUMBRANCE_AURAS,
             std::size(ENCUMBRANCE_AURAS), tiers.encumbrance);

    bool criminal = NotorietySystem::GetCriminalFlagDuration(player) > 0;
    if (criminal != tiers.criminal || (criminal && !player->HasAura(CRIMINAL_AURA)))
    {
        if (criminal && SpellExists(CRIMINAL_AURA))
            player->AddAura(CRIMINAL_AURA, player);
        else if (!criminal && player->HasAura(CRIMINAL_AURA))
            player->RemoveAurasDueToSpell(CRIMINAL_AURA);
        tiers.criminal = criminal;
    }
}

void MortalAuras::RemoveAll(Player* player)
{
    if (!player)
        return;

    for (uint32 spellId : HUNGER_AURAS)
        if (player->HasAura(spellId))
            player->RemoveAurasDueToSpell(spellId);
    for (uint32 spellId : ENCUMBRANCE_AURAS)
        if (player->HasAura(spellId))
            player->RemoveAurasDueToSpell(spellId);
    if (player->HasAura(CRIMINAL_AURA))
        player->RemoveAurasDueToSpell(CRIMINAL_AURA);

    s_applied.erase(player->GetGUID().GetCounter());
}
