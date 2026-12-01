#ifndef MORTAL_ENCUMBRANCE_H
#define MORTAL_ENCUMBRANCE_H

#include "Common.h"
#include "Player.h"

// Approximate carried weight. This core pin does not load item_template
// weight, so weight is derived from item class/subclass/item level until a
// real weight source is imported.
class MortalEncumbrance
{
public:
    static uint32 GetWeight(Player* player);
    static uint32 GetMaxWeight(Player* player);
    static bool IsOverloaded(Player* player);

private:
    static uint32 ItemWeight(Item* item);
};

#endif
