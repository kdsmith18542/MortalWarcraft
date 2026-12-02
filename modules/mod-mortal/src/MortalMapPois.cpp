#include "MortalMapPois.h"
#include "Player.h"
#include "Log.h"
#include "DatabaseEnv.h"
#include "DBCStores.h"
#include "MortalHooks.h"
#include "ZoneRiskHandler.h"
#include <algorithm>
#include <cstdio>
#include <ctime>
#include <string>
#include <unordered_set>
#include <utility>
#include <vector>

namespace
{
struct MapPoi
{
    uint32 id = 0;
    std::string code;
    std::string category;
    uint32 mapId = 0;
    float x = 0.0f;
    float y = 0.0f;
    float z = 0.0f;
    std::string discovery;
    uint32 zoneId = 0;
    uint32 wmaId = 0;
    std::string mapFile;
    uint32 flags = 0;
    std::string icon;
    std::string label;
    std::string notes;
};

std::vector<MapPoi> s_pois;

std::unordered_set<uint32> LoadDiscovered(uint32 guid)
{
    std::unordered_set<uint32> ids;
    QueryResult result = CharacterDatabase.Query(
        "SELECT poi_id FROM mortal_player_poi_discovery WHERE guid = {}", guid);
    if (!result)
        return ids;
    do
    {
        ids.insert(result->Fetch()[0].Get<uint32>());
    } while (result->NextRow());
    return ids;
}

void Discover(uint32 guid, uint32 poiId)
{
    CharacterDatabase.Execute(
        "INSERT IGNORE INTO mortal_player_poi_discovery (guid, poi_id, discovered_at) "
        "VALUES ({}, {}, {})", guid, poiId, uint32(time(nullptr)));
}

bool IsVisible(MapPoi const& poi, std::unordered_set<uint32> const& discovered, Player* player)
{
    if (poi.discovery == "NEVER")
        return false;

    if (poi.discovery == "VISITED" && !discovered.count(poi.id))
        return false;

    // Flag bit 1: only reveal while the player is in the red zone itself.
    if ((poi.flags & 1) &&
        (poi.zoneId != player->GetZoneId() || ZoneRiskHandler::GetRiskTierForPlayer(player) < 2))
        return false;

    return true;
}
}

void MortalMapPois::Load()
{
    s_pois.clear();

    QueryResult result = WorldDatabase.Query(
        "SELECT id, code, category, map_id, position_x, position_y, position_z, "
        "discovery_mode, zone_id, wma_id, map_file, flags, icon_hint, label, notes FROM mortal_map_pois");
    if (!result)
    {
        LOG_WARN("module", ">> mod-mortal: mortal_map_pois is empty or missing");
        return;
    }

    do
    {
        Field* fields = result->Fetch();
        MapPoi poi;
        poi.id = fields[0].Get<uint32>();
        poi.code = fields[1].Get<std::string>();
        poi.category = fields[2].Get<std::string>();
        poi.mapId = fields[3].Get<uint32>();
        poi.x = fields[4].Get<float>();
        poi.y = fields[5].Get<float>();
        poi.z = fields[6].Get<float>();
        poi.discovery = fields[7].Get<std::string>();
        poi.zoneId = fields[8].Get<uint32>();
        poi.wmaId = fields[9].IsNull() ? 0 : fields[9].Get<uint32>();
        poi.mapFile = fields[10].IsNull() ? "" : fields[10].Get<std::string>();
        poi.flags = fields[11].Get<uint32>();
        poi.icon = fields[12].IsNull() ? "map" : fields[12].Get<std::string>();
        poi.label = fields[13].IsNull() ? poi.code : fields[13].Get<std::string>();
        poi.notes = fields[14].IsNull() ? "" : fields[14].Get<std::string>();
        s_pois.push_back(std::move(poi));
    } while (result->NextRow());

    LOG_INFO("module", ">> mod-mortal: loaded {} map POIs", uint32(s_pois.size()));
}

uint32 MortalMapPois::Count()
{
    return uint32(s_pois.size());
}

void MortalMapPois::SendPins(Player* player)
{
    if (!player || s_pois.empty())
        return;

    uint32 guid = player->GetGUID().GetCounter();
    uint32 zoneId = player->GetZoneId();

    // VISITED POIs are revealed by entering their zone.
    for (MapPoi const& poi : s_pois)
        if (poi.discovery == "VISITED" && poi.zoneId == zoneId)
            Discover(guid, poi.id);

    std::unordered_set<uint32> discovered = LoadDiscovered(guid);

    MortalHooks::SendAddonMessage(player, "MORTAL_PACKET", "MAP_PINS:CLEAR");

    uint32 sent = 0;
    for (MapPoi const& poi : s_pois)
    {
        if (!IsVisible(poi, discovered, player))
            continue;

        if (!poi.wmaId || poi.mapFile.empty())
        {
            LOG_DEBUG("module", "mod-mortal: POI {} has no WorldMapArea id", poi.code);
            continue;
        }

        float x = poi.x;
        float y = poi.y;
        Map2ZoneCoordinates(x, y, poi.zoneId); // 0..100 client map coords
        if (x < 0.0f || x > 100.0f || y < 0.0f || y > 100.0f)
        {
            LOG_DEBUG("module", "mod-mortal: POI {} has no map bounds", poi.code);
            continue;
        }

        std::string label = poi.label;
        std::replace(label.begin(), label.end(), ':', ' ');
        std::replace(label.begin(), label.end(), '|', '/');

        char coords[64];
        std::snprintf(coords, sizeof(coords), "%.4f:%.4f", x / 100.0f, y / 100.0f);

        MortalHooks::SendAddonMessage(
            player, "MORTAL_PACKET",
            "MAP_PINS:" + poi.mapFile + ":" + coords + ":" +
                poi.icon + ":" + label);
        ++sent;
    }

    LOG_INFO("module", "mod-mortal: sent {} map pins to {}", sent, player->GetName());
}
