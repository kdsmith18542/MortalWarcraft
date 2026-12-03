-- ==================================================
-- Project Mortal Warcraft
-- Feature: Risk Zone Banner (Client-Side)
-- Description: Large banner when entering Yellow/Red zones
-- Spec: 15-ui-client.md
-- ==================================================

local RiskBannerFrame = CreateFrame("Frame", "MortalUIRiskBanner", UIParent)
RiskBannerFrame:SetSize(520, 170)
RiskBannerFrame:SetPoint("CENTER", UIParent, "CENTER", 0, 200)
if MortalUITheme then
    MortalUITheme.ApplyPanel(RiskBannerFrame, { alpha = 0.94 })
else
    RiskBannerFrame:SetBackdrop({
        bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
        edgeFile = "Interface\\DialogFrame\\UI-DialogBox-Border",
        tile = true,
        tileSize = 32,
        edgeSize = 32,
        insets = { left = 8, right = 8, top = 8, bottom = 8 }
    })
end
RiskBannerFrame:EnableMouse(false)
RiskBannerFrame:Hide()

-- Banner title (zone name) + subtitle (rules) + hint
local BannerText = RiskBannerFrame:CreateFontString(nil, "OVERLAY", "GameFontNormalHuge")
BannerText:SetPoint("TOP", RiskBannerFrame, "TOP", 0, -24)
BannerText:SetText("")

local BannerSub = RiskBannerFrame:CreateFontString(nil, "OVERLAY", "GameFontNormalLarge")
BannerSub:SetPoint("TOP", BannerText, "BOTTOM", 0, -10)
BannerSub:SetText("")

local BannerHint = RiskBannerFrame:CreateFontString(nil, "OVERLAY", "GameFontHighlight")
BannerHint:SetPoint("TOP", BannerSub, "BOTTOM", 0, -12)
BannerHint:SetWidth(470)
BannerHint:SetJustifyH("CENTER")
BannerHint:SetJustifyV("TOP")
BannerHint:SetText("")

-- Fade in/out instead of a hard pop
RiskBannerFrame.fadeIn = RiskBannerFrame:CreateAnimationGroup()
local fi = RiskBannerFrame.fadeIn:CreateAnimation("Alpha")
fi:SetFromAlpha(0)
fi:SetToAlpha(1)
fi:SetDuration(0.4)
fi:SetOrder(1)

RiskBannerFrame.fadeOut = RiskBannerFrame:CreateAnimationGroup()
local fo = RiskBannerFrame.fadeOut:CreateAnimation("Alpha")
fo:SetFromAlpha(1)
fo:SetToAlpha(0)
fo:SetDuration(0.6)
fo:SetOrder(1)
RiskBannerFrame.fadeOut:SetScript("OnFinished", function()
    RiskBannerFrame:Hide()
    RiskBannerFrame:SetAlpha(1)
end)

local hideTimer = 0
RiskBannerFrame:SetScript("OnUpdate", function(self, elapsed)
    if not self:IsShown() or hideTimer <= 0 then return end
    hideTimer = hideTimer - elapsed
    if hideTimer <= 0 then
        self.fadeOut:Play()
    end
end)

-- Show risk zone banner
local lastZoneType = nil
local function ShowRiskBanner(zoneType, lootRules, crimeConsequences)
    if zoneType == "green" then
        lastZoneType = "green"
        RiskBannerFrame:Hide()
        return
    end

    -- The server pushes ZONE_TYPE every 2s; only react to a transition.
    if zoneType == lastZoneType then
        return
    end
    lastZoneType = zoneType

    -- The detailed zone-signage panel covers the same transition; showing
    -- both stacks a banner on top of it.
    if MortalUIZoneSignage and MortalUIZoneSignage.ShowZoneSignage then
        RiskBannerFrame:Hide()
        return
    end

    local isRed = zoneType == "red"
    local color = isRed and "FF3C3C" or "FFD700"
    local zoneName = isRed and "!! FULL-LOOT ZONE !!" or "- MID-RISK ZONE -"

    BannerText:SetText(string.format("|cFF%s%s|r", color, zoneName))
    BannerSub:SetText(string.format("|cFF%sYou are entering %s territory|r",
        color, isRed and "lawless" or "contested"))
    BannerHint:SetText(isRed
        and "All items drop on death. PvP is always enabled. Friendly fire is active."
        or "Attacking innocents flags you Criminal. Criminals drop all items on death.")

    if MortalUITheme then
        MortalUITheme.ApplyPanel(RiskBannerFrame, { red = isRed, alpha = 0.94 })
    else
        RiskBannerFrame:SetBackdropBorderColor(isRed and 1 or 1, isRed and 0 or 0.85, 0, 1)
    end

    RiskBannerFrame:Show()
    RiskBannerFrame.fadeIn:Play()
    hideTimer = 6

    -- Show notification
    if MortalUINotifications then
        local notificationType = isRed and "error" or "warning"
        local title = isRed and "Entered Red Zone" or "Entered Yellow Zone"
        local message = isRed and "Extreme danger! Criminal acts have severe consequences." or "Caution advised. Some rules may differ."
        MortalUINotifications.Show(title, message, notificationType, {
            duration = 8,
            sound = isRed and "igQuestFailed" or "igPlayerInvite"
        })
    end
end

-- Register for zone change events
local ZoneChangeFrame = CreateFrame("Frame")
ZoneChangeFrame:RegisterEvent("ZONE_CHANGED_NEW_AREA")
ZoneChangeFrame:SetScript("OnEvent", function(self, event)
    if event == "ZONE_CHANGED_NEW_AREA" then
        -- A new zone may have the same risk tier; allow the banner again.
        lastZoneType = nil
        -- Request zone type from server
        if MortalPacketHandler then
            C_ChatInfo.SendAddonMessage("MORTAL_PACKET", "QUERY_ZONE_TYPE", "WHISPER", UnitName("player"))
        end
    end
end)

-- Handle zone type packet
local function OnZoneTypePacket(data)
    if #data >= 1 then
        local zoneType = data[1] or "green"
        local lootRules = data[2] or ""
        local crimeConsequences = data[3] or ""
        ShowRiskBanner(zoneType, lootRules, crimeConsequences)
    end
end

if MortalPacketHandler then
    MortalPacketHandler:RegisterHandler(MortalPacketHandler.PACKET_TYPES.ZONE_TYPE, OnZoneTypePacket)
end

-- Export
MortalUIRiskBanner = {
    ShowRiskBanner = ShowRiskBanner
}
