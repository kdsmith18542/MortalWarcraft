-- ==================================================
-- Project Mortal Warcraft
-- Feature: Minimap Risk Zone Overlays (Client-Side)
-- Description: Visual overlays on minimap for risk zones
-- Spec: 15-ui-client.md section 13.3
-- ==================================================

local MinimapOverlaysFrame = CreateFrame("Frame", "MortalUIMinimapOverlays", Minimap)
MinimapOverlaysFrame:SetAllPoints(Minimap)
-- Must sit above the minimap art; BACKGROUND puts the ring behind it.
MinimapOverlaysFrame:SetFrameStrata("HIGH")
MinimapOverlaysFrame:SetFrameLevel(Minimap:GetFrameLevel() + 10)
MinimapOverlaysFrame:EnableMouse(false)

-- Risk tint on the vanilla minimap ring, so the overlay stays circular.
-- Uses a centered ring asset: UI-Minimap-Border is an atlas, so tinting it
-- draws a shifted quadrant over the minimap.
local zoneRing = MinimapOverlaysFrame:CreateTexture(nil, "OVERLAY")
zoneRing:SetTexture("Interface\\AddOns\\MortalUI\\Textures\\RiskRing")
zoneRing:SetTexCoord(0, 1, 0, 1)
zoneRing:SetPoint("CENTER", Minimap, "CENTER", 0, 0)
zoneRing:SetSize(Minimap:GetWidth() + 16, Minimap:GetHeight() + 16)
zoneRing:Hide()
MinimapOverlaysFrame.zoneRing = zoneRing

-- Warning icon for Red zones
local warningIcon = MinimapOverlaysFrame:CreateTexture(nil, "OVERLAY")
warningIcon:SetSize(32, 32)
warningIcon:SetPoint("TOPLEFT", Minimap, "TOPLEFT", 22, -22)
warningIcon:SetTexture("Interface\\Icons\\INV_Misc_Bone_01")
warningIcon:Hide()
MinimapOverlaysFrame.warningIcon = warningIcon

-- Current zone type
local currentZoneType = "green"

-- Apply minimap overlay based on zone type
local function ApplyMinimapOverlay(zoneType)
    currentZoneType = zoneType or "green"
    
    if zoneType == "green" then
        zoneRing:Hide()
        warningIcon:Hide()
    elseif zoneType == "yellow" then
        zoneRing:SetVertexColor(1.0, 1.0, 0.0)
        zoneRing:Show()
        warningIcon:Hide()
    elseif zoneType == "red" then
        zoneRing:SetVertexColor(1.0, 0.0, 0.0)
        zoneRing:Show()
        warningIcon:Show()
    end
end

-- Update minimap when zone changes
local ZoneUpdateFrame = CreateFrame("Frame")
ZoneUpdateFrame:RegisterEvent("ZONE_CHANGED_NEW_AREA")
ZoneUpdateFrame:RegisterEvent("CHAT_MSG_ADDON")

ZoneUpdateFrame:SetScript("OnEvent", function(self, event, ...)
    if event == "ZONE_CHANGED_NEW_AREA" then
        -- Request zone type from server
        if C_ChatInfo then
            C_ChatInfo.SendAddonMessage("MORTAL_PACKET", "QUERY_ZONE_TYPE", "WHISPER", UnitName("player"))
        end
    elseif event == "CHAT_MSG_ADDON" then
        local prefix, message, channel, sender = ...
        if prefix == "MORTAL_RISK_ZONE" then
            -- Parse message: "riskTier:zoneName"
            local riskTierStr = strsplit(":", message)
            local riskTier = tonumber(riskTierStr) or 0
            
            local zoneType = "green"
            if riskTier == 2 then
                zoneType = "red"
            elseif riskTier == 1 then
                zoneType = "yellow"
            end
            
            ApplyMinimapOverlay(zoneType)
        end
    end
end)

-- Initialize on load
local function Initialize()
    -- Apply default overlay (Green zone)
    ApplyMinimapOverlay("green")
end

-- Hook into minimap updates
MinimapOverlaysFrame:SetScript("OnUpdate", function(self, elapsed)
    -- Keep overlay in sync with minimap
    if Minimap:IsVisible() then
        MinimapOverlaysFrame:Show()
    else
        MinimapOverlaysFrame:Hide()
    end
end)

-- Export
MortalUIMinimapOverlays = {
    ApplyMinimapOverlay = ApplyMinimapOverlay
}

SLASH_MORTALMAPTEST1 = "/mwmaptest"
SlashCmdList["MORTALMAPTEST"] = function(msg)
    msg = strlower(strtrim(msg or ""))
    if msg == "green" or msg == "yellow" or msg == "red" then
        ApplyMinimapOverlay(msg)
        print("|cff00FF00[MortalUI]|r map overlay test: " .. msg)
    else
        print("|cff00FF00[MortalUI]|r usage: /mwmaptest green|yellow|red")
    end
end

-- Initialize on load
Initialize()

print("[MortalUI] Minimap Overlays loaded")

