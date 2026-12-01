#ifndef MORTAL_STARTER_H
#define MORTAL_STARTER_H

#include "Common.h"
#include "Player.h"

// First-login starter packages. Your creation-screen class pick becomes a
// starting flavor package (seeded skills + attributes) that funnels into the
// classless skill system within the first hour of play.
class MortalStarter
{
public:
    static void OnLogin(Player* player);

private:
    static void ApplyStarter(Player* player);
    static uint32 StarterArmorSkill(uint8 cls);
    static void EnsureArmorMastery(Player* player);
};

#endif
