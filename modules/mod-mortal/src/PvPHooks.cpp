#include "PvPHooks.h"
#include "ZoneRiskHandler.h"
#include "NotorietySystem.h"
#include "BountyBoard.h"
#include "Player.h"
#include "Item.h"
#include "GameObject.h"
#include "LootMgr.h"
#include "ObjectMgr.h"
#include "WorldSession.h"
#include "Chat.h"

void PvPHooks::Load() { LOG_INFO("module", ">> mod-mortal: PvPHooks system loaded"); }
void PvPHooks::Unload() {}

void PvPHooks::OnDeath(Player* player, Unit* killer)
{
    if (!killer) return;
    if (Player* killerPlayer = killer->ToPlayer())
    {
        OnPlayerKillPlayer(killerPlayer, player);
        if (IsInRedZone(player))
            HandleLootOnDeath(player, killerPlayer);
    }
}

void PvPHooks::OnPlayerKillPlayer(Player* killer, Player* victim)
{
    NotorietySystem::OnPlayerKill(killer, victim);
    BountyBoard::OnPlayerKill(killer, victim);
}

void PvPHooks::HandleLootOnDeath(Player* victim, Player* killer)
{
    if (ZoneRiskHandler::GetRiskTierForPlayer(victim) != RISK_TIER_RED)
        return;
    HandleCorpseChest(victim, killer);
}

void PvPHooks::HandleCorpseChest(Player* victim, Player* killer)
{
    float x = victim->GetPositionX(), y = victim->GetPositionY();
    float z = victim->GetPositionZ(), o = victim->GetOrientation();
    uint32 mapId = victim->GetMapId();

    GameObject* corpseChest = victim->SummonGameObject(500000, x, y, z, o, 0, 0, 0, 0, 300);
    if (corpseChest)
    {
        corpseChest->loot.loot_type = LOOT_CORPSE;
        corpseChest->SetLootState(GO_READY);
    }

    auto transfer = [&](Item* item)
    {
        if (!item)
            return;

        ItemTemplate const* proto = item->GetTemplate();
        if (!proto || (proto->Class != ITEM_CLASS_ARMOR && proto->Class != ITEM_CLASS_WEAPON))
            return;

        // LootStoreItem min/max counts are uint8: clamp, never wrap.
        uint32 count = std::min<uint32>(item->GetCount(), 255);
        if (corpseChest)
            corpseChest->loot.AddItem(LootStoreItem(proto->ItemId, 0, 100.0f, false,
                LOOT_MODE_DEFAULT, 0, int32(count), uint8(count)));
        else if (killer)
            killer->AddItem(proto->ItemId, count);
    };

    for (uint8 i = EQUIPMENT_SLOT_START; i < EQUIPMENT_SLOT_END; ++i)
        if (Item* item = victim->GetItemByPos(INVENTORY_SLOT_BAG_0, i))
        {
            transfer(item);
            victim->RemoveItem(INVENTORY_SLOT_BAG_0, i, true);
        }

    // Bag slots run BAG_START..BAG_END (BAG_0=255 never satisfies < END).
    // Iterate backwards so per-slot removal can't skip entries.
    for (uint8 i = INVENTORY_SLOT_BAG_START; i < INVENTORY_SLOT_BAG_END; ++i)
        if (Bag* bag = victim->GetBagByPos(i))
            for (uint32 k = bag->GetBagSize(); k-- > 0; )
            {
                uint8 j = uint8(k);
                if (Item* item = bag->GetItemByPos(j))
                {
                    transfer(item);
                    bag->RemoveItem(j, true);
                }
            }
}

bool PvPHooks::IsInRedZone(Player* player) { return ZoneRiskHandler::GetRiskTierForPlayer(player) == RISK_TIER_RED; }
bool PvPHooks::IsInYellowZone(Player* player) { return ZoneRiskHandler::GetRiskTierForPlayer(player) == RISK_TIER_YELLOW; }
