#include "MortalGathering.h"
#include "MortalMastery.h"
#include "MortalStats.h"
#include "MortalSurvival.h"
#include "MortalEncumbrance.h"
#include "MortalMapPois.h"
#include "BountyBoard.h"
#include "MortalCombatSkills.h"
#include "LootMgr.h"
#include "MortalAttributes.h"
#include "ScriptMgr.h"
#include "Chat.h"

using namespace Acore::ChatCommands;

// Player-facing Mortal commands (SEC_PLAYER). The MortalUI panels send these
// when you click +/- on attributes or Invest on a mastery tree.
class mod_mortal_CommandScript : public CommandScript
{
public:
    mod_mortal_CommandScript() : CommandScript("mod_mortal_CommandScript") { }

    ChatCommandTable GetCommands() const override
    {
        static ChatCommandTable mwAttrTable =
        {
            { "str", HandleMwAttrStrCommand, SEC_PLAYER, Console::No },
            { "agi", HandleMwAttrAgiCommand, SEC_PLAYER, Console::No },
            { "sta", HandleMwAttrStaCommand, SEC_PLAYER, Console::No },
            { "int", HandleMwAttrIntCommand, SEC_PLAYER, Console::No },
            { "spi", HandleMwAttrSpiCommand, SEC_PLAYER, Console::No },
        };

        static ChatCommandTable mwMasteryTable =
        {
            { "spend",  HandleMwMasterySpendCommand,  SEC_PLAYER, Console::No },
            { "respec", HandleMwMasteryRespecCommand, SEC_PLAYER, Console::No },
            { "grant",  HandleMwMasteryGrantCommand,  SEC_MODERATOR, Console::No },
        };

        static ChatCommandTable mwBountyTable =
        {
            { "post", HandleMwBountyPostCommand, SEC_PLAYER, Console::No },
            { "info", HandleMwBountyInfoCommand, SEC_PLAYER, Console::No },
        };

        static ChatCommandTable mwTable =
        {
            { "attr",    mwAttrTable },
            { "mastery", mwMasteryTable },
            { "status",  HandleMwStatusCommand, SEC_PLAYER, Console::No },
            { "stats",   HandleMwStatsCommand,  SEC_PLAYER, Console::No },
            { "strip",   HandleMwStripCommand,  SEC_PLAYER, Console::No },
            { "hunger",  HandleMwHungerCommand, SEC_MODERATOR, Console::No },
            { "weight",  HandleMwWeightCommand, SEC_PLAYER, Console::No },
            { "pins",    HandleMwPinsCommand,   SEC_MODERATOR, Console::No },
            { "bounty",  mwBountyTable },
            { "craft",   HandleMwCraftCommand, SEC_PLAYER, Console::No },
            { "spawnlog", HandleMwSpawnLogCommand, SEC_MODERATOR, Console::No },
            { "book",    HandleMwBookCommand, SEC_MODERATOR, Console::No },
        };

        static ChatCommandTable commandTable =
        {
            { "mw", mwTable }
        };

        return commandTable;
    }

    static bool SpendAttr(ChatHandler* handler, uint32 stat, Optional<uint32> amount)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        uint32 n = amount ? *amount : 1;
        if (MortalMastery::SpendPool(player, stat, n))
            MortalMastery::SendSummary(player);
        return true;
    }

    static bool HandleMwAttrStrCommand(ChatHandler* handler, Optional<uint32> amount) { return SpendAttr(handler, 0, amount); }
    static bool HandleMwAttrAgiCommand(ChatHandler* handler, Optional<uint32> amount) { return SpendAttr(handler, 1, amount); }
    static bool HandleMwAttrStaCommand(ChatHandler* handler, Optional<uint32> amount) { return SpendAttr(handler, 2, amount); }
    static bool HandleMwAttrIntCommand(ChatHandler* handler, Optional<uint32> amount) { return SpendAttr(handler, 3, amount); }
    static bool HandleMwAttrSpiCommand(ChatHandler* handler, Optional<uint32> amount) { return SpendAttr(handler, 4, amount); }

    static bool HandleMwMasterySpendCommand(ChatHandler* handler, std::string const& tree)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return false;

        uint32 t = MASTERY_TREE_COUNT;
        if (tree == "warlord") t = MASTERY_WARLORD;
        else if (tree == "guardian") t = MASTERY_GUARDIAN;
        else if (tree == "explorer") t = MASTERY_EXPLORER;
        else
        {
            handler->SendSysMessage("Usage: .mw mastery spend <warlord|guardian|explorer>");
            return false;
        }

        if (MortalMastery::Invest(player, t))
            MortalMastery::SendSummary(player);
        // Always true: Invest already explains failures, and returning false
        // makes the core append command help text.
        return true;
    }

    static bool HandleMwStatsCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return false;

        handler->SendSysMessage("STR " + std::to_string(MortalAttributes::GetAttributePoints(player, 0)) +
            " AGI " + std::to_string(MortalAttributes::GetAttributePoints(player, 1)) +
            " STA " + std::to_string(MortalAttributes::GetAttributePoints(player, 2)) +
            " INT " + std::to_string(MortalAttributes::GetAttributePoints(player, 3)) +
            " SPI " + std::to_string(MortalAttributes::GetAttributePoints(player, 4)) +
            " | HP " + std::to_string(player->GetMaxHealth()) +
            " Mana " + std::to_string(player->GetMaxPower(POWER_MANA)) +
            " AP " + std::to_string(MortalStats::GetSpecAP(player, false)) +
            " SP " + std::to_string(MortalStats::GetSpecSP(player)));
        return true;
    }

    static bool HandleMwMasteryGrantCommand(ChatHandler* handler, std::string const& tree)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;

        uint32 t = MASTERY_TREE_COUNT;
        if (tree == "warlord") t = MASTERY_WARLORD;
        else if (tree == "guardian") t = MASTERY_GUARDIAN;
        else if (tree == "explorer") t = MASTERY_EXPLORER;
        else
        {
            handler->SendSysMessage("Usage: .mw mastery grant <warlord|guardian|explorer>");
            return true;
        }

        MortalMastery::GrantTestPoint(player, t);
        MortalMastery::SendSummary(player);
        return true;
    }

    static bool HandleMwMasteryRespecCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return false;
        MortalMastery::Respec(player);
        MortalMastery::SendSummary(player);
        return true;
    }

    static bool HandleMwBookCommand(ChatHandler* handler, std::string const& kind)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;

        uint32 entry = 0;
        if (kind == "fire") entry = 900010;
        else if (kind == "frost") entry = 900011;
        else if (kind == "shadow") entry = 900012;
        else if (kind == "heal") entry = 900013;
        else
        {
            handler->SendSysMessage("Usage: .mw book <fire|frost|shadow|heal>");
            return true;
        }

        if (player->AddItem(entry, 1))
            handler->SendSysMessage("Tome added to your bags. Use it to learn the spell.");
        else
            handler->SendSysMessage("Your bags are full.");
        return true;
    }

    static bool HandleMwSpawnLogCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;

        float x = player->GetPositionX() + 2.0f;
        float y = player->GetPositionY();
        float z = player->GetPositionZ();
        float o = player->GetOrientation();
        GameObject* log = player->SummonGameObject(500001, x, y, z, o, 0, 0, 0, 0, 300);
        if (log)
            handler->SendSysMessage("Fallen Log spawned. Right-click it to gather Rough Wood.");
        else
            handler->SendSysMessage("Failed to spawn Fallen Log (template missing?).");
        return true;
    }

    static bool HandleMwCraftCommand(ChatHandler* handler, std::string const& recipe)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;

        if (recipe != "plank")
        {
            handler->SendSysMessage("Usage: .mw craft plank (2 Rough Wood -> 1 Wooden Plank)");
            return true;
        }

        if (player->GetItemCount(900000, false) < 2)
        {
            handler->SendSysMessage("You need 2 Rough Wood. Loot a Fallen Log.");
            return true;
        }

        player->DestroyItemCount(900000, 2, true);
        if (!player->AddItem(900001, 1))
        {
            player->AddItem(900000, 2);
            handler->SendSysMessage("Your bags are full.");
            return true;
        }

        MortalCombatSkills::GainSkill(player, MORTAL_SKILL_CARPENTRY, 1);
        handler->SendSysMessage("Crafted a Wooden Plank. Carpentry improved.");
        return true;
    }

    static bool HandleMwBountyPostCommand(ChatHandler* handler, uint32 gold)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        Player* target = player->GetSelectedPlayer();
        if (!target || target == player)
        {
            handler->SendSysMessage("Select another player first.");
            return true;
        }
        if (gold == 0)
        {
            handler->SendSysMessage("Usage: .mw bounty post <gold>");
            return true;
        }
        BountyBoard::PostBounty(player, target, gold);
        return true;
    }

    static bool HandleMwBountyInfoCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        Player* target = player->GetSelectedPlayer();
        if (!target)
        {
            handler->SendSysMessage("Select a player first.");
            return true;
        }
        uint32 bounty = BountyBoard::GetBountyOnPlayer(target);
        handler->SendSysMessage("Bounty on " + target->GetName() + ": " +
            std::to_string(bounty) + " gold.");
        return true;
    }

    static bool HandleMwWeightCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        uint32 weight = MortalEncumbrance::GetWeight(player);
        uint32 maxWeight = MortalEncumbrance::GetMaxWeight(player);
        handler->SendSysMessage("Weight: " + std::to_string(weight) + " / " +
            std::to_string(maxWeight) + (weight > maxWeight ? " (overloaded)" : ""));
        return true;
    }

    static bool HandleMwPinsCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        handler->SendSysMessage("Map POIs loaded: " + std::to_string(MortalMapPois::Count()) + ".");
        MortalMapPois::SendPins(player);
        handler->SendSysMessage("Pins re-sent for zone " + std::to_string(player->GetZoneId()) + ".");
        return true;
    }

    static bool HandleMwHungerCommand(ChatHandler* handler, Optional<uint32> value)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return true;
        if (value)
        {
            MortalSurvival::SetHunger(player, uint8(*value));
            handler->SendSysMessage("Hunger set to " + std::to_string(MortalSurvival::GetHunger(player)) + ".");
        }
        else
            handler->SendSysMessage("Hunger: " + std::to_string(MortalSurvival::GetHunger(player)) + ".");
        return true;
    }

    static bool HandleMwStripCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return false;
        MortalGathering::EnforceClasslessSpells(player);
        return true;
    }

    static bool HandleMwStatusCommand(ChatHandler* handler)
    {
        Player* player = handler->GetSession()->GetPlayer();
        if (!player)
            return false;
        MortalMastery::SendSummary(player);
        return true;
    }
};

void AddSC_mod_mortal_commands()
{
    new mod_mortal_CommandScript();
}
