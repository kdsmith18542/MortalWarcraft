#ifndef MORTAL_SURVIVAL_H
#define MORTAL_SURVIVAL_H

#include "Common.h"
#include "Player.h"

// Persistent hunger. Ticks down while in world; food/drink restores it;
// at zero the character takes small starvation damage.
class MortalSurvival
{
public:
    static void Load();
    static void Unload();

    static void OnLogin(Player* player);
    static void OnLogout(Player* player);
    static void Update(uint32 diff);

    static uint8 GetHunger(Player* player);
    static int32 GetTemperature(Player* player);
    static void SetHunger(Player* player, uint8 value);
    static void RestoreHunger(Player* player, uint8 amount);

private:
    static void Save(Player* player);
};

#endif
