#ifndef MORTAL_AURAS_H
#define MORTAL_AURAS_H

#include "Common.h"

class Player;

// Applies the custom 900xx hunger / encumbrance / crime auras so the client
// shows the tier and the core enforces its effect. The module keeps the tier
// state; this class only reconciles auras when the state changes.
class MortalAuras
{
public:
    static void Load();
    static void Unload();
    static void Sync(Player* player);
    static void RemoveAll(Player* player);

    // Exposed for tests / commands.
    static uint32 HungerAura(uint8 hunger);
    static uint32 EncumbranceAura(Player* player);
    static uint32 const CRIMINAL_AURA = 90040;

private:
    static void SwapTier(Player* player, uint32 desired, uint32 const* group,
                         size_t count, uint32& applied);
};

#endif
