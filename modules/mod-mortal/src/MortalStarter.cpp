#include "MortalStarter.h"
#include "MortalAttributes.h"
#include "MortalCombatSkills.h"
#include "MortalGathering.h"
#include "MortalMastery.h"
#include "MortalStats.h"
#include "Chat.h"
#include "WorldSession.h"
#include "Log.h"

#define STARTER_POOL_GRANT 10

void MortalStarter::OnLogin(Player* player)
{
    if (MortalMastery::HasStarter(player))
    {
        EnsureArmorMastery(player);
        return;
    }
    ApplyStarter(player);
}

uint32 MortalStarter::StarterArmorSkill(uint8 cls)
{
    switch (cls)
    {
        case CLASS_WARRIOR:
        case CLASS_PALADIN:
        case CLASS_DEATH_KNIGHT:
            return MORTAL_SKILL_ARMOR_PLATE;
        case CLASS_HUNTER:
        case CLASS_SHAMAN:
            return MORTAL_SKILL_ARMOR_MAIL;
        case CLASS_ROGUE:
        case CLASS_DRUID:
            return MORTAL_SKILL_ARMOR_LEATHER;
        default:
            return MORTAL_SKILL_ARMOR_CLOTH;
    }
}

void MortalStarter::EnsureArmorMastery(Player* player)
{
    // Backfill for characters created before armor masteries existed.
    uint32 total = 0;
    for (uint32 skill = MORTAL_SKILL_ARMOR_CLOTH; skill <= MORTAL_SKILL_ARMOR_PLATE; ++skill)
        total += MortalCombatSkills::GetSkillValue(player, skill);

    if (total == 0)
        MortalCombatSkills::SetSkillValue(player, StarterArmorSkill(player->getClass()), 10);
}

void MortalStarter::ApplyStarter(Player* player)
{
    uint8 cls = player->getClass();

    uint32 skillA = MORTAL_SKILL_SWORDS, skillB = MORTAL_SKILL_DEFENSE;
    uint32 armorSkill = MORTAL_SKILL_ARMOR_CLOTH;
    uint32 str = 4, agi = 2, sta = 4, intel = 0, spi = 2;
    char const* flavor = "wanderer";

    switch (cls)
    {
        case CLASS_WARRIOR:
            skillA = MORTAL_SKILL_SWORDS; skillB = MORTAL_SKILL_DEFENSE;
            str = 6; agi = 2; sta = 4; intel = 0; spi = 0;
            flavor = "warrior"; break;
        case CLASS_PALADIN:
            skillA = MORTAL_SKILL_MACES; skillB = MORTAL_SKILL_BLOCKING;
            str = 5; agi = 0; sta = 5; intel = 0; spi = 2;
            flavor = "crusader"; break;
        case CLASS_HUNTER:
            skillA = MORTAL_SKILL_BOWS; skillB = MORTAL_SKILL_DEFENSE;
            str = 0; agi = 7; sta = 3; intel = 0; spi = 2;
            flavor = "tracker"; break;
        case CLASS_ROGUE:
            skillA = MORTAL_SKILL_SWORDS; skillB = MORTAL_SKILL_STEALTH;
            str = 3; agi = 7; sta = 2; intel = 0; spi = 0;
            flavor = "cutpurse"; break;
        case CLASS_PRIEST:
            skillA = MORTAL_SKILL_MAGIC_SHADOW; skillB = MORTAL_SKILL_DEFENSE;
            str = 0; agi = 0; sta = 2; intel = 5; spi = 5;
            flavor = "acolyte"; break;
        case CLASS_DEATH_KNIGHT:
            skillA = MORTAL_SKILL_SWORDS; skillB = MORTAL_SKILL_DEFENSE;
            str = 6; agi = 0; sta = 6; intel = 0; spi = 0;
            flavor = "deathsworn blade"; break;
        case CLASS_SHAMAN:
            skillA = MORTAL_SKILL_MACES; skillB = MORTAL_SKILL_DEFENSE;
            str = 4; agi = 0; sta = 4; intel = 0; spi = 4;
            flavor = "far-seer"; break;
        case CLASS_MAGE:
            skillA = MORTAL_SKILL_MAGIC_ARCANE; skillB = MORTAL_SKILL_MAGIC_FIRE;
            str = 0; agi = 0; sta = 2; intel = 8; spi = 2;
            flavor = "arcanist"; break;
        case CLASS_WARLOCK:
            skillA = MORTAL_SKILL_MAGIC_SHADOW; skillB = MORTAL_SKILL_MAGIC_FIRE;
            str = 0; agi = 0; sta = 2; intel = 8; spi = 2;
            flavor = "hexer"; break;
        case CLASS_DRUID:
            skillA = MORTAL_SKILL_MACES; skillB = MORTAL_SKILL_DEFENSE;
            str = 4; agi = 4; sta = 0; intel = 0; spi = 4;
            flavor = "wildblood"; break;
        default:
            break;
    }

    armorSkill = StarterArmorSkill(cls);

    MortalCombatSkills::SetSkillValue(player, skillA, 10);
    MortalCombatSkills::SetSkillValue(player, armorSkill, 10);
    MortalCombatSkills::SetSkillValue(player, skillB, 10);

    if (str)   MortalAttributes::SetAttributePoints(player, 0, str);
    if (agi)   MortalAttributes::SetAttributePoints(player, 1, agi);
    if (sta)   MortalAttributes::SetAttributePoints(player, 2, sta);
    if (intel) MortalAttributes::SetAttributePoints(player, 3, intel);
    if (spi)   MortalAttributes::SetAttributePoints(player, 4, spi);

    MortalMastery::MarkStarter(player, STARTER_POOL_GRANT);
    MortalGathering::EnforceClasslessSpells(player);
    MortalStats::Apply(player);

    // Mortal is classless: no vanilla class starter spells, racials are being
    // replaced by backgrounds. Only the gathering baseline is granted.
    LOG_INFO("module", "mod-mortal: New character {} (guid {}) starts with {} spells in spellbook.",
        player->GetName(), player->GetGUID().GetCounter(), player->GetSpellMap().size());
    player->SetHealth(player->GetMaxHealth());
    if (player->GetMaxPower(POWER_MANA) > 0)
        player->SetPower(POWER_MANA, player->GetMaxPower(POWER_MANA));

    ChatHandler chat(player->GetSession());
    chat.SendSysMessage(std::string("You arrive as a ") + flavor + ". The old paths are broken: no trainers, no talent trees.");
    chat.SendSysMessage("Your Mortal skills grow by use. Press N to open your Mastery (Warlord, Guardian, Explorer).");
    chat.SendSysMessage("You hold " + std::to_string(STARTER_POOL_GRANT) + " attribute points. Spend them in the Mortal panel of your character sheet (C).");
}
