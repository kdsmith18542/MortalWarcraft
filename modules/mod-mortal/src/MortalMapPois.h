#ifndef MORTAL_MAP_POIS_H
#define MORTAL_MAP_POIS_H

#include "Common.h"

class Player;

// Server-driven world-map POIs. The registry lives in mortal_map_pois;
// visibility is ALWAYS / VISITED (auto-discovered on entering the zone) /
// NEVER, plus the red-zone-only flag bit.
class MortalMapPois
{
public:
    static void Load();
    static void SendPins(Player* player);
    static uint32 Count();
};

#endif
