#ifndef MORTAL_MASTERY_H
#define MORTAL_MASTERY_H

#include "Common.h"
#include "Player.h"
#include "DatabaseEnv.h"

// Mastery replaces the vanilla talent system. Points are earned from total
// Mortal skill points (1 per 50, max 24) and invested into one of three
// trees. Each invested point immediately empowers the character with bonus
// points in the tree's signature attribute (server-side, capped like all
// attributes). Unspent attribute pool points are distributed by the player
// through the Mortal character panel (.mw attr).
enum MortalMasteryTree
{
    MASTERY_WARLORD   = 0, // Offense  -> Strength
    MASTERY_GUARDIAN  = 1, // Defense  -> Stamina
    MASTERY_EXPLORER  = 2, // Survival -> Agility
    MASTERY_TREE_COUNT = 3
};

#define MAX_MASTERY_POINTS 24
#define SKILL_POINTS_PER_MASTERY 50
#define MASTERY_ATTRIBUTE_GIFT 2
#define ATTR_POOL_PER_LEVEL 5

class MortalMastery
{
public:
    static void Load();
    static void Unload();

    static void OnLogin(Player* player);
    static void OnLogout(Player* player);

    // Earned from lifetime skill points; invested via Invest().
    static uint32 GetEarnedPoints(Player* player);
    static uint32 GetInvested(Player* player, uint32 tree);
    static uint32 GetAvailable(Player* player);
    static bool Invest(Player* player, uint32 tree);
    static void Respec(Player* player);
    static void GrantTestPoint(Player* player, uint32 tree);

    // Free attribute pool (starter grant + per derived level).
    static uint32 GetAttrPool(Player* player);
    static void GrantPool(Player* player, uint32 amount);
    static bool SpendPool(Player* player, uint32 statType, uint32 amount);

    // First-login starter bookkeeping.
    static bool HasStarter(Player* player);
    static void MarkStarter(Player* player, uint32 poolGrant);

    // Called when derived level rises; grants pool per level gained.
    static void OnDerivedLevelUp(Player* player, uint32 oldLevel, uint32 newLevel);

    static void SendSummary(Player* player);

    static char const* TreeName(uint32 tree);
    static uint32 TreeSignatureStat(uint32 tree);

private:
    static void EnsureActives(Player* player);
    static void LoadProgress(Player* player);
    static void SaveProgress(Player* player);
};

#endif
