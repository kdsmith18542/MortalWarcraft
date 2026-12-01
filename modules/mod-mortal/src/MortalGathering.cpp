#include "MortalGathering.h"
#include "Chat.h"
#include "WorldSession.h"
#include "DBCStores.h"
#include "SpellMgr.h"
#include <vector>

// Profession spells (trainer-taught in vanilla).
static uint32 const s_professionSpells[] =
{
    2575,  // Mining
    2366,  // Herb Gathering (Herbalism)
    8613,  // Skinning
    7620,  // Fishing
    2656,  // Smelting (mining sub-skill)
};

// Node tracking, also trainer-taught.
static uint32 const s_trackingSpells[] =
{
    2580,  // Find Minerals
    2383,  // Find Herbs
    43308, // Find Fish
};

// Core kit: the generic vanilla Interrupt spell (32747): no cost, no
// weapon requirement, 3s lockout, visible in the spellbook.
static uint32 const s_kitSpells[] =
{
    32747,
};

// Classless learned abilities from tomes; never stripped.
static uint32 const s_bookSpells[] =
{
    133, 116, 686, 5185,
};

// Tools required by the gathering casts.
static uint32 const s_tools[] =
{
    2901, // Mining Pick
    7005, // Skinning Knife
    6256, // Fishing Pole
};

static bool IsGatheringBaseline(uint32 spellId)
{
    for (uint32 id : s_professionSpells)
        if (id == spellId)
            return true;
    for (uint32 id : s_trackingSpells)
        if (id == spellId)
            return true;
    for (uint32 id : s_kitSpells)
        if (id == spellId)
            return true;
    for (uint32 id : s_bookSpells)
        if (id == spellId)
            return true;
    return false;
}

bool MortalGathering::EnsureSpell(Player* player, uint32 spellId)
{
    if (player->HasSpell(spellId))
        return false;
    player->learnSpell(spellId, false);
    return true;
}

bool MortalGathering::EnsureTool(Player* player, uint32 itemId)
{
    if (player->GetItemCount(itemId, true) > 0)
        return false;
    return player->AddItem(itemId, 1);
}

void MortalGathering::OnLogin(Player* player)
{
    uint32 learned = 0;
    for (uint32 spellId : s_professionSpells)
        if (EnsureSpell(player, spellId))
            ++learned;
    for (uint32 spellId : s_trackingSpells)
        if (EnsureSpell(player, spellId))
            ++learned;

    if (!player->HasSkill(SKILL_RIDING))
        player->SetSkill(SKILL_RIDING, 0, 1, 75);

    uint32 kit = 0;
    for (uint32 spellId : s_kitSpells)
        if (EnsureSpell(player, spellId))
            ++kit;

    uint32 tools = 0;
    for (uint32 itemId : s_tools)
        if (EnsureTool(player, itemId))
            ++tools;

    if (kit > 0)
        ChatHandler(player->GetSession()).SendSysMessage(
            "Mortal Interrupt granted. Use Shift-I, /interrupt, or the Mortal Kit bar.");
    if (tools > 0)
        ChatHandler(player->GetSession()).SendSysMessage(
            "Gathering kit granted: Mining Pick, Skinning Knife, Fishing Pole. "
            "Mining, Herbalism, Skinning, and Fishing are unlocked.");
    else if (learned > 0 && kit == 0)
        ChatHandler(player->GetSession()).SendSysMessage(
            "Gathering professions and node tracking unlocked.");
}

void MortalGathering::EnforceClasslessSpells(Player* player)
{
    // Mortal is classless: strip vanilla class abilities (SkillLine category 7)
    // learned from default skills. Gathering baseline, lockpicking, mounts,
    // companions, racials, proficiencies and languages are untouched.
    std::vector<uint32> toRemove;
    for (auto const& pair : player->GetSpellMap())
    {
        uint32 spellId = pair.first;
        PlayerSpell const* state = pair.second;
        if (!state || state->State == PLAYERSPELL_REMOVED)
            continue;
        if (IsGatheringBaseline(spellId))
            continue;

        SkillLineAbilityMapBounds bounds = sSpellMgr->GetSkillLineAbilityMapBounds(spellId);
        bool isClassAbility = false;
        for (auto itr = bounds.first; itr != bounds.second; ++itr)
        {
            uint32 skillLine = itr->second->SkillLine;
            if (skillLine == SKILL_LOCKPICKING || skillLine == SKILL_MOUNTS || skillLine == SKILL_COMPANIONS)
                continue;
            SkillLineEntry const* entry = sSkillLineStore.LookupEntry(skillLine);
            if (entry && entry->categoryId == SKILL_CATEGORY_CLASS)
            {
                isClassAbility = true;
                break;
            }
        }
        if (isClassAbility)
            toRemove.push_back(spellId);
    }

    for (uint32 id : toRemove)
        player->removeSpell(id, SPEC_MASK_ALL, false);

    if (!toRemove.empty())
        LOG_INFO("module", "mod-mortal: Removed {} vanilla class spells from {} (guid {}).",
            toRemove.size(), player->GetName(), player->GetGUID().GetCounter());
}
