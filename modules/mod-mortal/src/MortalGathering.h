#ifndef MORTAL_GATHERING_H
#define MORTAL_GATHERING_H

#include "Common.h"
#include "Player.h"

// Mortal is classless and has no trainers, but vanilla gathering is gated
// behind trainer-taught profession spells, tracking, and tools. This grants
// the baseline kit on login so gathering can be tested and used.
class MortalGathering
{
public:
    static void OnLogin(Player* player);
    static void EnforceClasslessSpells(Player* player);

private:
    static bool EnsureSpell(Player* player, uint32 spellId);
    static bool EnsureTool(Player* player, uint32 itemId);
};

#endif
