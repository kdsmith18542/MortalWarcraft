-- ==================================================
-- Project Mortal Warcraft
-- Feature: Mortal Kit bar (vanilla Interrupt)
-- Description: One secure button for the granted vanilla Interrupt spell
--              (32747). Square icon + standard border so the art is not
--              stretched like a wide action button.
-- ==================================================

-- Resolve by ID: patch-M reskins 32747 to "Mortal Interrupt", while clients
-- that have not installed the DBC patch still call it "Interrupt".
local INTERRUPT = GetSpellInfo(32747) or "Interrupt"

local Bar = CreateFrame("Frame", "MortalUICombatKit", UIParent)
Bar:SetSize(168, 58)
Bar:SetPoint("BOTTOM", UIParent, "BOTTOM", 0, 120)
Bar:SetBackdrop({
    bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
    edgeFile = "Interface\\DialogFrame\\UI-DialogBox-Border",
    tile = true,
    tileSize = 16,
    edgeSize = 16,
    insets = { left = 4, right = 4, top = 4, bottom = 4 }
})
Bar:SetBackdropColor(0.008, 0.01, 0.018, 0.9)
Bar:SetMovable(true)
Bar:EnableMouse(true)
Bar:RegisterForDrag("LeftButton")
Bar:SetScript("OnDragStart", function(self) self:StartMoving() end)
Bar:SetScript("OnDragStop", function(self) self:StopMovingOrSizing() end)
Bar:SetClampedToScreen(true)
Bar:Show()

local title = Bar:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
title:SetPoint("TOP", Bar, "TOP", 0, -6)
title:SetText("Mortal Kit")

local interrupt = CreateFrame("Button", "MortalKitInterruptButton", Bar, "SecureActionButtonTemplate")
interrupt:SetSize(36, 36)
interrupt:SetPoint("LEFT", Bar, "LEFT", 14, -2)
interrupt:SetAttribute("type", "spell")
interrupt:SetAttribute("spell", INTERRUPT)
interrupt:RegisterForClicks("AnyUp")

local icon = interrupt:CreateTexture(nil, "ARTWORK")
icon:SetPoint("TOPLEFT", interrupt, "TOPLEFT", 2, -2)
icon:SetPoint("BOTTOMRIGHT", interrupt, "BOTTOMRIGHT", -2, 2)
icon:SetTexture("Interface\\Icons\\INV_ThrowingKnife_06")
icon:SetTexCoord(0.08, 0.92, 0.08, 0.92)

local border = interrupt:CreateTexture(nil, "OVERLAY")
border:SetTexture("Interface\\Buttons\\UI-Quickslot2")
border:SetAllPoints(interrupt)

interrupt:SetHighlightTexture("Interface\\Buttons\\ButtonHilight-Square", "ADD")

local label = Bar:CreateFontString(nil, "OVERLAY", "GameFontNormal")
label:SetPoint("LEFT", interrupt, "RIGHT", 10, 1)
label:SetText("Interrupt")
label:SetTextColor(0.95, 0.82, 0.35)

local sub = Bar:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
sub:SetPoint("TOP", label, "BOTTOM", 0, -2)
sub:SetText("Shift-I")

interrupt:SetScript("OnEnter", function(self)
    GameTooltip:SetOwner(self, "ANCHOR_TOP")
    GameTooltip:SetText("Mortal Interrupt")
    GameTooltip:AddLine("Stops the target's cast. 3s lockout.", 1, 1, 1)
    GameTooltip:AddLine("Shift-I, /interrupt, or click.", 0.8, 0.8, 0.8)
    GameTooltip:Show()
end)
interrupt:SetScript("OnLeave", function() GameTooltip:Hide() end)

-- Fast fallback; secure button/keybind is reliable in combat.
SLASH_MORTALINTERRUPT1 = "/interrupt"
SlashCmdList["MORTALINTERRUPT"] = function()
    CastSpellByName(INTERRUPT)
end
SLASH_MORTALKIT1 = "/kit"
SlashCmdList["MORTALKIT"] = function()
    if Bar:IsShown() then Bar:Hide() else Bar:Show() end
end

if GetBindingAction("SHIFT-I") == "" then
    SetBindingClick("SHIFT-I", "MortalKitInterruptButton")
else
    DEFAULT_CHAT_FRAME:AddMessage("|cffffd200Mortal Kit:|r Shift-I is already bound. Click the kit button or use /interrupt.", 1, 0.82, 0.0)
end
