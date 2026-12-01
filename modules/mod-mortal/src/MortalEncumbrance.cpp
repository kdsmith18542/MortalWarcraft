#include "MortalEncumbrance.h"

uint32 MortalEncumbrance::ItemWeight(Item* item)
{
    if (!item)
        return 0;

    ItemTemplate const* proto = item->GetTemplate();
    if (!proto)
        return 0;

    uint32 unit = 1;
    switch (proto->Class)
    {
        case ITEM_CLASS_WEAPON:
            unit = 3 + proto->ItemLevel / 10;
            break;
        case ITEM_CLASS_ARMOR:
            unit = 2 + proto->ItemLevel / 20;
            if (proto->SubClass >= ITEM_SUBCLASS_ARMOR_CLOTH && proto->SubClass <= ITEM_SUBCLASS_ARMOR_PLATE)
                unit += proto->SubClass - ITEM_SUBCLASS_ARMOR_CLOTH;
            break;
        case ITEM_CLASS_CONSUMABLE:
        case ITEM_CLASS_TRADE_GOODS:
        case ITEM_CLASS_PROJECTILE:
            unit = 1 + proto->ItemLevel / 20;
            break;
        default:
            unit = 1 + proto->ItemLevel / 20;
            break;
    }

    return unit * item->GetCount();
}

uint32 MortalEncumbrance::GetWeight(Player* player)
{
    uint32 total = 0;

    // Equipped gear + bag slots + backpack.
    for (uint8 slot = EQUIPMENT_SLOT_START; slot < INVENTORY_SLOT_BAG_END; ++slot)
    {
        if (slot >= INVENTORY_SLOT_BAG_START && slot < INVENTORY_SLOT_BAG_END)
        {
            if (Bag* bag = player->GetBagByPos(slot))
            {
                if (Item* bagItem = player->GetItemByPos(INVENTORY_SLOT_BAG_0, slot))
                    total += ItemWeight(bagItem);

                for (uint32 i = 0; i < bag->GetBagSize(); ++i)
                    if (Item* item = bag->GetItemByPos(i))
                        total += ItemWeight(item);
            }
        }
        else if (Item* item = player->GetItemByPos(INVENTORY_SLOT_BAG_0, slot))
            total += ItemWeight(item);
    }

    // Backpack slots.
    for (uint8 slot = INVENTORY_SLOT_ITEM_START; slot < INVENTORY_SLOT_ITEM_END; ++slot)
        if (Item* item = player->GetItemByPos(INVENTORY_SLOT_BAG_0, slot))
            total += ItemWeight(item);

    return total;
}

uint32 MortalEncumbrance::GetMaxWeight(Player* player)
{
    // Spec 84: Strength increases carrying capacity.
    return 100 + player->GetStat(STAT_STRENGTH) * 5;
}

bool MortalEncumbrance::IsOverloaded(Player* player)
{
    return GetWeight(player) > GetMaxWeight(player);
}
