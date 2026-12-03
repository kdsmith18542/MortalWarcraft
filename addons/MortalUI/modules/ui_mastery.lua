-- ==================================================
-- Project Mortal Warcraft
-- Feature: Mortal mastery page (talent replacement)
-- Description: Pressing N opens the Warlord / Guardian / Explorer mastery
--              trees instead of the dead vanilla talent frame. Investing a
--              point immediately grants the tree's signature attribute gift.
-- Spec: 01-progression.md (Mastery Trees replace talents)
-- ==================================================

local Mastery = {
    earned = 0,
    invested = { 0, 0, 0 },
}

local TREES = {
    { key = "warlord",   name = "Warlord",   gift = "+2 Strength per point",  active = "Rallying Cry",     desc = "Offense. Your weapon arts hit harder." },
    { key = "guardian",  name = "Guardian",  gift = "+2 Stamina per point",   active = "Bulwark Stance",   desc = "Defense. You endure what would kill others." },
    { key = "explorer",  name = "Explorer",  gift = "+2 Agility per point",   active = "Pathfinder's Step", desc = "Survival. Move faster, strike first." },
}

local function Available()
    local spent = Mastery.invested[1] + Mastery.invested[2] + Mastery.invested[3]
    if Mastery.earned > spent then return Mastery.earned - spent end
    return 0
end

-- The frame must NOT be named "MortalUIMastery": that global is the public API table (set at
-- the bottom of this file), and UISpecialFrames resolves frames by global name, so Esc would
-- look up the table instead of the frame and never close the panel.
local Frame = CreateFrame("Frame", "MortalUIMasteryFrame", UIParent)
Frame:SetSize(380, 340)
Frame:SetPoint("CENTER", UIParent, "CENTER", 0, 40)
Frame:SetBackdrop({
    bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
    edgeFile = "Interface\\DialogFrame\\UI-DialogBox-Border",
    tile = true,
    tileSize = 16,
    edgeSize = 16,
    insets = { left = 4, right = 4, top = 4, bottom = 4 },
})
Frame:SetBackdropColor(0.008, 0.01, 0.018, 0.98)
Frame:SetMovable(true)
Frame:EnableMouse(true)
Frame:SetClampedToScreen(true)
Frame:Hide()
tinsert(UISpecialFrames, "MortalUIMasteryFrame")

local title = Frame:CreateFontString(nil, "OVERLAY", "GameFontNormalLarge")
title:SetPoint("TOP", Frame, "TOP", 0, -12)
title:SetText("Mortal Mastery")

local subtitle = Frame:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
subtitle:SetPoint("TOP", title, "BOTTOM", 0, -6)
subtitle:SetText("Talents are dead. Choose how the wilds shape you.")

local availText = Frame:CreateFontString(nil, "OVERLAY", "GameFontNormal")
availText:SetPoint("TOP", subtitle, "BOTTOM", 0, -8)

local closeBtn = CreateFrame("Button", nil, Frame, "UIPanelCloseButton")
closeBtn:SetPoint("TOPRIGHT", Frame, "TOPRIGHT", -2, -2)

local investButtons = {}

local function Refresh()
    availText:SetText(string.format("Earned: %d   Available: %d   (1 per 50 skill points, 24 max)",
        Mastery.earned, Available()))
    for i, btn in ipairs(investButtons) do
        if Available() > 0 then btn:Enable() else btn:Disable() end
        btn:SetText(string.format("Invest (%d)", Mastery.invested[i]))
    end
end

local y = -86
for i, tree in ipairs(TREES) do
    local name = Frame:CreateFontString(nil, "OVERLAY", "GameFontNormal")
    name:SetPoint("TOPLEFT", Frame, "TOPLEFT", 20, y)
    name:SetText(tree.name)
    name:SetTextColor(0.95, 0.82, 0.35)

    local gift = Frame:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
    gift:SetPoint("TOPLEFT", name, "BOTTOMLEFT", 0, -2)
    gift:SetWidth(340)
    gift:SetJustifyH("LEFT")
    gift:SetText(tree.gift .. "\n" .. tree.desc .. "\nActive: " .. tree.active)

    local btn = CreateFrame("Button", nil, Frame, "UIPanelButtonTemplate")
    btn:SetSize(110, 22)
    btn:SetPoint("TOPRIGHT", Frame, "TOPRIGHT", -20, y + 4)
    btn:SetScript("OnClick", function()
        SendChatMessage(".mw mastery spend " .. tree.key, "SAY")
    end)
    investButtons[i] = btn
    y = y - 64
end

local hint = Frame:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
hint:SetPoint("BOTTOM", Frame, "BOTTOM", 0, 14)
hint:SetText("Points persist. Gifts respect the 150 / 400 attribute caps.")

local function Toggle()
    if Frame:IsShown() then Frame:Hide() else Refresh() Frame:Show() end
end

-- The N key (and the talents micro-button) opens mastery, never the dead
-- vanilla talent frame. Talents grant zero points on this realm.
if ToggleTalentFrame then
    function ToggleTalentFrame() Toggle() end
end

-- Vanilla hides the talent button below level 10, so provide entry points
-- that exist from level 1.
SLASH_MORTALMASTERY1 = "/mastery"
SLASH_MORTALMASTERY2 = "/mortal"
SlashCmdList["MORTALMASTERY"] = function() Toggle() end

if PlayerTalentFrame then PlayerTalentFrame:Hide() end

local function OnMasteryPacket(data)
    Mastery.earned = tonumber(data[1]) or 0
    Mastery.invested[1] = tonumber(data[2]) or 0
    Mastery.invested[2] = tonumber(data[3]) or 0
    Mastery.invested[3] = tonumber(data[4]) or 0
    if Frame:IsShown() then Refresh() end
end

if MortalPacketHandler then
    MortalPacketHandler:RegisterHandler("MASTERY", OnMasteryPacket)
end

MortalUIMastery = Mastery
MortalUIMastery.Refresh = Refresh
MortalUIMastery.Toggle = Toggle
