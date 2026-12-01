-- ==================================================
-- Project Mortal Warcraft
-- Feature: World-map POI pins (client-side)
-- Description: Draws server-driven pins on the 3.3.5a world map.
-- ==================================================
--
-- The embedded HandyNotes is a registry stub only (it never renders a node),
-- so pins are drawn directly on WorldMapButton. The server sends:
--   MAP_PINS:CLEAR
--   MAP_PINS:<mapFile>:<x>:<y>:<iconHint>:<label>    (x/y normalized 0..1)
--
-- Pins are matched by map FILE name (GetMapInfo), not by numeric map id:
-- GetCurrentMapAreaID is unreliable across client builds (observed 302 for a
-- map whose WorldMapArea.dbc id is 301), while the file name is exact.
--

local MapPins = { pins = {}, pool = {} }

local ICONS = {
    bank = "Interface\\Icons\\INV_Misc_Coin_01",
    auction = "Interface\\Icons\\INV_Misc_Coin_02",
    inn = "Interface\\Icons\\INV_Misc_Fork&Knife",
    shrine = "Interface\\Icons\\Spell_Holy_PrayerOfHealing",
    stronghold = "Interface\\Icons\\Ability_Warrior_ShieldWall",
    hellgate = "Interface\\Icons\\Spell_Shadow_SoulLeech_1",
    world_boss = "Interface\\Icons\\Achievement_Boss_Illidan",
    caravan = "Interface\\Icons\\INV_Misc_Map_01",
    resource = "Interface\\Icons\\INV_Misc_Gem_01",
    map = "Interface\\Icons\\INV_Misc_Map_01"
}

local function GetCurrentMapFile()
    -- 3.3.5a: GetMapInfo returns the file name first (no numeric id).
    if GetMapInfo then
        local file = GetMapInfo()
        if file and file ~= "" then
            return file
        end
    end
    return nil
end

local function MapParent()
    return WorldMapButton or WorldMapDetailFrame
end

local function CreatePin(parent)
    local pin = CreateFrame("Frame", nil, parent)
    pin:SetSize(18, 18)
    pin:SetFrameStrata("HIGH")
    pin:EnableMouse(true)

    local icon = pin:CreateTexture(nil, "OVERLAY")
    icon:SetPoint("TOPLEFT", 1, -1)
    icon:SetPoint("BOTTOMRIGHT", -1, 1)
    icon:SetTexCoord(0.08, 0.92, 0.08, 0.92)
    pin.icon = icon

    local border = pin:CreateTexture(nil, "OVERLAY")
    border:SetTexture("Interface\\Buttons\\UI-Quickslot2")
    border:SetAllPoints()
    pin.border = border

    pin:SetScript("OnEnter", function(self)
        GameTooltip:SetOwner(self, "ANCHOR_RIGHT")
        GameTooltip:SetText(self.label or "Point of interest", 1, 1, 1)
        GameTooltip:AddLine("Mortal map pin", 0.8, 0.8, 0.8)
        GameTooltip:Show()
    end)
    pin:SetScript("OnLeave", function()
        GameTooltip:Hide()
    end)

    pin:Hide()
    return pin
end

function MapPins:Refresh()
    for _, pin in ipairs(self.pool) do
        pin:Hide()
    end

    if not WorldMapFrame or not WorldMapFrame:IsShown() then
        return
    end

    local parent = MapParent()
    local mapFile = GetCurrentMapFile()
    if not parent or not mapFile then
        return
    end

    local width, height = parent:GetWidth(), parent:GetHeight()
    if not width or width == 0 or not height or height == 0 then
        return
    end

    local shown = 0
    for _, data in pairs(self.pins) do
        if data.mapFile == mapFile then
            shown = shown + 1
            local pin = self.pool[shown]
            if not pin then
                pin = CreatePin(parent)
                self.pool[shown] = pin
            end
            pin:SetParent(parent)
            pin:ClearAllPoints()
            pin:SetPoint("CENTER", parent, "TOPLEFT", data.x * width, -data.y * height)
            pin.icon:SetTexture(ICONS[data.icon] or ICONS.map)
            pin.label = data.label
            pin:Show()
        end
    end
end

function MapPins:AddPin(mapFile, x, y, icon, label)
    if not mapFile or mapFile == "" then
        return
    end
    x, y = tonumber(x), tonumber(y)
    if not x or not y then
        return
    end
    self.pins[string.format("%s:%.4f:%.4f", mapFile, x, y)] = {
        mapFile = mapFile,
        x = x,
        y = y,
        icon = icon,
        label = label
    }
    self:Refresh()
end

local function OnMapPinsPacket(data)
    if not data or #data == 0 then
        return
    end

    if data[1] == "CLEAR" then
        MapPins.pins = {}
        MapPins:Refresh()
        return
    end

    local mapFile = data[1]
    local x = tonumber(data[2])
    local y = tonumber(data[3])
    if mapFile and mapFile ~= "" and x and y then
        MapPins:AddPin(mapFile, x, y, data[4] or "map", data[5] or "Point of interest")
    end
end

if MortalPacketHandler then
    MortalPacketHandler:RegisterHandler(MortalPacketHandler.PACKET_TYPES.MAP_PINS, OnMapPinsPacket)
end

local events = CreateFrame("Frame")
events:RegisterEvent("PLAYER_LOGIN")
events:RegisterEvent("WORLD_MAP_UPDATE")
events:SetScript("OnEvent", function()
    MapPins:Refresh()
end)

if WorldMapFrame then
    WorldMapFrame:HookScript("OnShow", function()
        MapPins:Refresh()
    end)
    WorldMapFrame:HookScript("OnHide", function()
        for _, pin in ipairs(MapPins.pool) do
            pin:Hide()
        end
    end)
end

MortalUIMapPins = MapPins

-- Client-only render test: /mwpin [x y] places a pin at the current map center.
SLASH_MORTALPIN1 = "/mwpin"
SlashCmdList["MORTALPIN"] = function(msg)
    local mapFile = GetCurrentMapFile()
    if not mapFile then
        print("|cffff0000[MortalUI]|r open the world map first")
        return
    end
    local x, y = msg:match("([%d%.]+)%s+([%d%.]+)")
    x = tonumber(x) or 0.5
    y = tonumber(y) or 0.5
    MapPins:AddPin(mapFile, x, y, "shrine", "MortalUI test pin")
    print(string.format("|cff00FF00[MortalUI]|r pin at %.2f, %.2f on %s", x, y, mapFile))
end
