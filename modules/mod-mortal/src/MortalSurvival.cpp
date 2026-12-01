#include "MortalSurvival.h"
#include "Chat.h"
#include "DatabaseEnv.h"
#include "WorldSession.h"
#include "WorldSessionMgr.h"
#include <unordered_map>
#include <algorithm>
#include <ctime>

#define HUNGER_TICK_MS 60000
#define HUNGER_WARNING_20 20
#define HUNGER_WARNING_10 10
#define STARVE_TICK_MS 30000

struct SurvivalState
{
    uint8 hunger = 100;
    uint32 starveTimer = 0;
    int32 lastTemp = 0;
};

static std::unordered_map<uint32, SurvivalState> s_survival;
static uint32 s_hungerTimer = 0;

void MortalSurvival::Load()
{
    LOG_INFO("module", ">> mod-mortal: MortalSurvival loaded (hunger 100 = fed, 0 = starving)");
}

void MortalSurvival::Unload()
{
    s_survival.clear();
}

void MortalSurvival::OnLogin(Player* player)
{
    uint32 guid = player->GetGUID().GetCounter();
    SurvivalState& state = s_survival[guid];

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_SURVIVAL);
    stmt->SetData(0, guid);
    PreparedQueryResult result = CharacterDatabase.Query(stmt);
    if (result)
    {
        Field* fields = result->Fetch();
        state.hunger = std::min<uint8>(fields[0].Get<uint8>(), 100);
        state.lastTemp = GetTemperature(player);
    }
}

void MortalSurvival::OnLogout(Player* player)
{
    Save(player);
    s_survival.erase(player->GetGUID().GetCounter());
}

void MortalSurvival::Update(uint32 diff)
{
    s_hungerTimer += diff;
    if (s_hungerTimer < HUNGER_TICK_MS)
        return;
    s_hungerTimer = 0;

    for (auto const& [accountId, session] : sWorldSessionMgr->GetAllSessions())
    {
        Player* player = session ? session->GetPlayer() : nullptr;
        if (!player || !player->IsInWorld())
            continue;

        uint32 guid = player->GetGUID().GetCounter();
        SurvivalState& state = s_survival[guid];

        if (state.hunger > 0)
        {
            --state.hunger;
            if (state.hunger == HUNGER_WARNING_20 || state.hunger == HUNGER_WARNING_10)
                ChatHandler(player->GetSession()).SendSysMessage(
                    "Hunger is low (" + std::to_string(state.hunger) + "). Eat food to recover.");
        }

        int32 temp = GetTemperature(player);
        if (temp != state.lastTemp)
        {
            if (temp <= -20)
                ChatHandler(player->GetSession()).SendSysMessage(
                    "The cold bites. Find shelter or a fire.");
            else if (temp >= 30)
                ChatHandler(player->GetSession()).SendSysMessage(
                    "The heat is oppressive. Find shade or water.");
            state.lastTemp = temp;
        }

        if (state.hunger == 0)
        {
            state.starveTimer += HUNGER_TICK_MS;
            if (state.starveTimer >= STARVE_TICK_MS)
            {
                state.starveTimer = 0;
                uint32 damage = std::max<uint32>(1, player->GetMaxHealth() / 100);
                uint32 health = player->GetHealth();
                if (health > 1)
                {
                    player->SetHealth(health > damage ? health - damage : 1);
                    ChatHandler(player->GetSession()).SendSysMessage(
                        "You are starving. Find food.");
                }
            }
        }

        Save(player);
    }
}

int32 MortalSurvival::GetTemperature(Player* player)
{
    uint32 map = player->GetMapId();
    uint32 zone = player->GetZoneId();

    if (map == 571) // Northrend
    {
        if (zone == 67 || zone == 210 || zone == 495) // Storm Peaks, Icecrown, Howling Fjord
            return -30;
        return -20;
    }

    switch (zone)
    {
        case 440:  // Tanaris
        case 1377: // Silithus
        case 4:    // Blasted Lands
        case 46:   // Burning Steppes
        case 490:  // Un'Goro Crater
        case 51:   // Searing Gorge
            return 30;
        default:
            return 0;
    }
}

uint8 MortalSurvival::GetHunger(Player* player)
{
    auto it = s_survival.find(player->GetGUID().GetCounter());
    return it != s_survival.end() ? it->second.hunger : 100;
}

void MortalSurvival::SetHunger(Player* player, uint8 value)
{
    value = std::min<uint8>(value, 100);
    s_survival[player->GetGUID().GetCounter()].hunger = value;
    Save(player);
}

void MortalSurvival::RestoreHunger(Player* player, uint8 amount)
{
    uint32 guid = player->GetGUID().GetCounter();
    SurvivalState& state = s_survival[guid];
    if (state.hunger >= 100)
        return;

    state.hunger = std::min<uint8>(100, state.hunger + amount);
    Save(player);
}

void MortalSurvival::Save(Player* player)
{
    auto it = s_survival.find(player->GetGUID().GetCounter());
    if (it == s_survival.end())
        return;

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_REP_MORTAL_SURVIVAL);
    stmt->SetData(0, player->GetGUID().GetCounter());
    stmt->SetData(1, it->second.hunger);
    stmt->SetData(2, uint32(time(nullptr)));
    CharacterDatabase.Execute(stmt);
}
