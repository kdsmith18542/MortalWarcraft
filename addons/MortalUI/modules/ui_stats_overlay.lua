-- ==================================================
-- Project Mortal Warcraft
-- Feature: Mortal progression page
-- Description: The final character tab lists Mortal stats, vanilla stats,
--              currencies, Mortal skills, and vanilla skills in one scrollable view.
-- Spec: 15-ui-client.md, 84-mortal-core-stats-and-combat-model.md
-- ==================================================

local StatsOverlay = {
    level = 1,
    attributeTotal = 0,
    attributes = { 0, 0, 0, 0, 0 },
    attrPool = 0,
    hunger = 100,
    weight = 0,
    maxWeight = 100,
    temperature = 0,
    influence = 0,
    stronghold = 0,
    marks = 0,
    achievementPoints = 0,
    mortalPoints = 0,
    tokens = 0,
    notoriety = 0,
    bounty = 0,
    skills = {},
}

local SKILL_NAMES = {
    "Swords", "Axes", "Maces", "Spears", "Bows", "Crossbows",
    "Defense", "Blocking", "Parrying", "Arcane", "Fire", "Frost",
    "Shadow", "Mining", "Herbalism", "Lumberjacking", "Skinning",
    "Fishing", "Stealth", "Lockpicking", "Blacksmithing",
    "Leatherworking", "Alchemy", "Carpentry", "Material Lore",
    "Pickpocket", "Riding", "Encumbrance",
    "Cloth", "Leather", "Mail", "Plate",
}

local function SkillCategory(id)
    if id <= 8 then return "Combat" end
    if id <= 12 then return "Magic" end
    if id <= 17 then return "Gathering" end
    if id >= 20 and id <= 24 then return "Crafting" end
    if id >= 28 then return "Armor" end
    return "Utility"
end

local function Money(copper)
    copper = tonumber(copper) or 0
    local gold = math.floor(copper / 10000)
    local silver = math.floor((copper % 10000) / 100)
    local bronze = copper % 100
    return string.format("%d g %d s %d c", gold, silver, bronze)
end

-- Character page is equipment/armory only.
if CharacterAttributesFrame then CharacterAttributesFrame:Hide() end
if CharacterResistanceFrame then CharacterResistanceFrame:Hide() end
if CharacterFrameTab1 then
    CharacterFrameTab1:SetText("Armory")
    PanelTemplates_TabResize(CharacterFrameTab1)
end
if CharacterFrameTab4 then CharacterFrameTab4:Hide() end
if SkillFrame then SkillFrame:Hide() end

local Page = CreateFrame("Frame", "MortalUIProgression", CharacterFrame)
-- CharacterFrame is 384 units wide but the stock art stops ~32 units short of that (its hit rect
-- is inset on the right), so the page is inset to match instead of spilling past the frame.
Page:SetPoint("TOPLEFT", CharacterFrame, "TOPLEFT", 14, -64)
Page:SetPoint("BOTTOMRIGHT", CharacterFrame, "BOTTOMRIGHT", -34, 78)
if MortalUITheme then
    MortalUITheme.ApplyPanel(Page, { alpha = 0.98 })
else
    Page:SetBackdrop({
        bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
        tile = true,
        tileSize = 16,
    })
    Page:SetBackdropColor(0.008, 0.01, 0.018, 0.98)
end
Page:SetID(5)
Page:Hide()

-- The title bar / portrait ring art belongs to the Armory sub-frame, so on this tab the portrait,
-- name and close button would float over the bare game world. Draw a header strip *behind* them
-- (a frame one level below CharacterFrame draws under the frame's own textures).
local Header = CreateFrame("Frame", nil, CharacterFrame)
Header:SetFrameLevel(math.max(0, CharacterFrame:GetFrameLevel() - 1))
Header:SetPoint("TOPLEFT", CharacterFrame, "TOPLEFT", 14, -16)
Header:SetPoint("BOTTOMRIGHT", Page, "TOPRIGHT", 0, -4)
if MortalUITheme then
    MortalUITheme.ApplyPanel(Header, { alpha = 0.98 })
else
    Header:SetBackdrop({
        bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
        tile = true,
        tileSize = 16,
    })
    Header:SetBackdropColor(0.008, 0.01, 0.018, 0.98)
end
Header:Hide()
Page:HookScript("OnShow", function() Header:Show() end)
Page:HookScript("OnHide", function() Header:Hide() end)
if not tContains(CHARACTERFRAME_SUBFRAMES, "MortalUIProgression") then
    table.insert(CHARACTERFRAME_SUBFRAMES, "MortalUIProgression")
end

local title = Page:CreateFontString(nil, "OVERLAY", "GameFontNormalLarge")
title:SetPoint("TOPLEFT", Page, "TOPLEFT", 16, -14)
title:SetText("|cFFE8B64CMortal Skills & Stats|r")

local masteryBtn = CreateFrame("Button", nil, Page, "UIPanelButtonTemplate")
masteryBtn:SetSize(110, 20)
masteryBtn:SetPoint("TOPRIGHT", Page, "TOPRIGHT", -28, -12)
masteryBtn:SetText("Mastery (N)")
masteryBtn:SetScript("OnClick", function()
    if MortalUIMastery then MortalUIMastery.Toggle() end
end)

local search = CreateFrame("EditBox", "MortalUISkillSearch", Page)
search:SetAutoFocus(false)
search:SetHeight(20)
search:SetPoint("TOPLEFT", Page, "TOPLEFT", 12, -40)
search:SetPoint("TOPRIGHT", Page, "TOPRIGHT", -28, -40)
search:SetFontObject(GameFontNormal)
search:SetTextInsets(6, 6, 0, 0)
search:SetBackdrop({
    bgFile = "Interface\\Tooltips\\UI-Tooltip-Background",
    edgeFile = "Interface\\Tooltips\\UI-Tooltip-Border",
    tile = true,
    tileSize = 8,
    edgeSize = 8,
    insets = { left = 2, right = 2, top = 2, bottom = 2 }
})
search:SetBackdropColor(0, 0, 0, 0.75)
search:SetScript("OnEscapePressed", function(self) self:ClearFocus() end)
search:SetScript("OnEnterPressed", function(self) self:ClearFocus() end)

-- An empty bordered box gives no hint that it filters the skill list below.
local searchHint = search:CreateFontString(nil, "OVERLAY", "GameFontDisableSmall")
searchHint:SetPoint("LEFT", search, "LEFT", 8, 0)
searchHint:SetText("Search skills...")
local function UpdateSearchHint()
    if search:HasFocus() or (search:GetText() or "") ~= "" then searchHint:Hide() else searchHint:Show() end
end
search:SetScript("OnEditFocusGained", UpdateSearchHint)
search:SetScript("OnEditFocusLost", UpdateSearchHint)

local scroll = CreateFrame("ScrollFrame", "MortalUISkillScroll", Page, "UIPanelScrollFrameTemplate")
scroll:SetPoint("TOPLEFT", Page, "TOPLEFT", 12, -66)
scroll:SetPoint("BOTTOMRIGHT", Page, "BOTTOMRIGHT", -28, 12)

local content = CreateFrame("Frame", nil, scroll)
content:SetWidth(296)
scroll:SetScrollChild(content)

local rows = {}
local function ClearRows()
    for _, row in ipairs(rows) do row:Hide() end
    rows = {}
end

local function Header(text, y)
    local row = CreateFrame("Frame", nil, content)
    row:SetPoint("TOPLEFT", content, "TOPLEFT", 0, -y)
    row:SetSize(296, 18)
    local label = row:CreateFontString(nil, "OVERLAY", "GameFontNormal")
    label:SetPoint("LEFT", row, "LEFT", 0, 0)
    label:SetText(text)
    label:SetTextColor(0.95, 0.82, 0.35)
    rows[#rows + 1] = row
    return y + 20
end

local function Row(labelText, valueText, y)
    local row = CreateFrame("Frame", nil, content)
    row:SetPoint("TOPLEFT", content, "TOPLEFT", 10, -y)
    row:SetSize(276, 14)
    local label = row:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
    label:SetPoint("LEFT", row, "LEFT", 0, 0)
    label:SetText(labelText)
    local value = row:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
    value:SetPoint("RIGHT", row, "RIGHT", 0, 0)
    value:SetJustifyH("RIGHT")
    value:SetText(valueText)
    rows[#rows + 1] = row
    return y + 14
end

local ATTR_KEYS = { "str", "agi", "sta", "int", "spi" }

local function AttrRow(index, labelText, y)
    local row = CreateFrame("Frame", nil, content)
    row:SetPoint("TOPLEFT", content, "TOPLEFT", 10, -y)
    row:SetSize(276, 16)
    local label = row:CreateFontString(nil, "OVERLAY", "GameFontHighlightSmall")
    label:SetPoint("LEFT", row, "LEFT", 0, 0)
    label:SetText(labelText)
    local value = row:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
    value:SetPoint("RIGHT", row, "RIGHT", -52, 0)
    value:SetJustifyH("RIGHT")
    value:SetText(tostring(StatsOverlay.attributes[index] or 0))
    local plus = CreateFrame("Button", nil, row, "UIPanelButtonTemplate")
    plus:SetSize(44, 16)
    plus:SetPoint("RIGHT", row, "RIGHT", 0, 0)
    plus:SetText("+")
    plus:SetScript("OnEnter", function(self)
        GameTooltip:SetOwner(self, "ANCHOR_RIGHT")
        GameTooltip:SetText("Spend 1 unspent point (Shift-click: 5)")
        GameTooltip:Show()
    end)
    plus:SetScript("OnLeave", function() GameTooltip:Hide() end)
    plus:SetScript("OnClick", function()
        local n = IsShiftKeyDown() and 5 or 1
        SendChatMessage(".mw attr " .. ATTR_KEYS[index] .. " " .. n, "SAY")
    end)
    if (StatsOverlay.attrPool or 0) > 0 then plus:Enable() else plus:Disable() end
    rows[#rows + 1] = row
    return y + 16
end

local function VanillaValue(fn, ...)
    if type(fn) ~= "function" then return "-" end
    local ok, value = pcall(fn, ...)
    if ok and value ~= nil then return tostring(value) end
    return "-"
end

local function Rebuild()
    ClearRows()
    local query = string.lower(search:GetText() or "")
    local y = 0

    y = Header("Mortal Stats", y)
    y = Row("Mortal Level", tostring(StatsOverlay.level), y)
    y = Row("Attribute Cap", string.format("%d / 400", StatsOverlay.attributeTotal), y)
    y = Row("Unspent Points", tostring(StatsOverlay.attrPool or 0), y)
    y = AttrRow(1, "Strength", y)
    y = AttrRow(2, "Agility", y)
    y = AttrRow(3, "Stamina", y)
    y = AttrRow(4, "Intellect", y)
    y = AttrRow(5, "Spirit", y)
    y = Row("Hunger", string.format("%d%%", StatsOverlay.hunger), y)
    y = Row("Weight", string.format("%d / %d", StatsOverlay.weight, StatsOverlay.maxWeight), y)
    y = Row("Temperature", StatsOverlay.temperature > 0 and tostring(StatsOverlay.temperature) or "Temperate", y)
    y = Row("Influence", StatsOverlay.influence > 0 and tostring(StatsOverlay.influence) or "None", y)
    y = Row("Stronghold", StatsOverlay.stronghold > 0 and tostring(StatsOverlay.stronghold) or "None", y)
    y = Row("Notoriety", tostring(StatsOverlay.notoriety), y)
    y = Row("Bounty", Money(StatsOverlay.bounty), y)

    y = Header("Vanilla Stats", y)
    y = Row("Health", VanillaValue(UnitHealth, "player") .. " / " .. VanillaValue(UnitHealthMax, "player"), y)
    y = Row("Mana", VanillaValue(UnitPower, "player") .. " / " .. VanillaValue(UnitPowerMax, "player"), y)
    y = Row("Armor", VanillaValue(UnitArmor, "player"), y)
    y = Row("Attack Power", VanillaValue(UnitAttackPower, "player"), y)
    local dmgMin, dmgMax = UnitDamage("player")
    y = Row("Damage", string.format("%s - %s", tostring(dmgMin or "-"), tostring(dmgMax or "-")), y)
    y = Row("Critical", VanillaValue(GetCritChance), y)
    y = Row("Haste", VanillaValue(GetHaste), y)
    y = Row("Talent Points", VanillaValue(UnitCharacterPoints, "player"), y)

    y = Header("Currencies", y)
    y = Row("Gold", Money(GetMoney()), y)
    y = Row("Honor", VanillaValue(GetHonorPoints), y)
    y = Row("Arena", VanillaValue(GetArenaPoints), y)
    -- Server hardcodes Marks/Achievement/Mortal Points/Tokens to 0
    -- (MortalHooks SendUiSnapshot); rows hidden until the data is real.

    y = Header("Mortal Skills", y)
    local lastCategory = nil
    for _, skill in ipairs(StatsOverlay.skills) do
        local name = SKILL_NAMES[skill.id + 1] or string.format("Skill %d", skill.id)
        if query == "" or string.find(string.lower(name), query, 1, true) then
            local category = SkillCategory(skill.id)
            if query == "" and category ~= lastCategory then
                y = Row(category, "", y)
                lastCategory = category
            end
            y = Row(name, string.format("%d / 100", skill.value), y)
        end
    end

    y = Header("Vanilla Skills", y)
    local n = GetNumSkillLines()
    for i = 1, n do
        local name, header, isExpanded, rank, temp, mod, maxRank = GetSkillLineInfo(i)
        if name and name ~= "" then
            if header then
                if query == "" then y = Row(name, "", y) end
            elseif query == "" or string.find(string.lower(name), query, 1, true) then
                local shown = tonumber(rank) or 0
                local maxShown = tonumber(maxRank) or 0
                y = Row(name, string.format("%d / %d", shown, maxShown), y)
            end
        end
    end

    content:SetHeight(math.max(y + 8, 1))
end

StatsOverlay.Rebuild = Rebuild
search:SetScript("OnTextChanged", function() UpdateSearchHint() Rebuild() end)

function StatsOverlay.UpdateStats(level, attributeTotal, skills, attributes, hunger, weight, maxWeight, temperature, influence, stronghold, marks, achievementPoints, mortalPoints, tokens, notoriety, bounty)
    StatsOverlay.level = level or 1
    StatsOverlay.attributeTotal = attributeTotal or 0
    StatsOverlay.skills = skills or {}
    StatsOverlay.attributes = attributes or { 0, 0, 0, 0, 0 }
    StatsOverlay.hunger = hunger or 100
    StatsOverlay.weight = weight or 0
    StatsOverlay.maxWeight = maxWeight or 100
    StatsOverlay.temperature = temperature or 0
    StatsOverlay.influence = influence or 0
    StatsOverlay.stronghold = stronghold or 0
    StatsOverlay.marks = marks or 0
    StatsOverlay.achievementPoints = achievementPoints or 0
    StatsOverlay.mortalPoints = mortalPoints or 0
    StatsOverlay.tokens = tokens or 0
    StatsOverlay.notoriety = notoriety or 0
    StatsOverlay.bounty = bounty or 0
    if Page:IsShown() then Rebuild() end
end



if CharacterFrameTab5 then
    CharacterFrameTab5:SetText("Mortal")
    CharacterFrameTab5:ClearAllPoints()
    CharacterFrameTab5:SetPoint("LEFT", CharacterFrameTab3, "RIGHT", -15, 0)
    CharacterFrameTab5:Show()
    PanelTemplates_TabResize(CharacterFrameTab5)
    PanelTemplates_SetNumTabs(CharacterFrame, 5)
    CharacterFrameTab5:SetScript("OnClick", function()
        ToggleCharacter("MortalUIProgression")
    end)
end

hooksecurefunc("CharacterFrame_ShowSubFrame", function(frameName)
    if frameName == "SkillFrame" then
        if SkillFrame then SkillFrame:Hide() end
        PanelTemplates_SetTab(CharacterFrame, 5)
        CharacterFrame_ShowSubFrame("MortalUIProgression")
    end
end)

CharacterFrame:HookScript("OnShow", function()
    if CharacterFrameTab4 then CharacterFrameTab4:Hide() end
    if SkillFrame then SkillFrame:Hide() end
-- Create the Mortal tab (stock UI only ships Tab1-4; nothing else creates Tab5).
if not CharacterFrameTab5 then
    CharacterFrameTab5 = CreateFrame("Button", "CharacterFrameTab5", CharacterFrame, "CharacterFrameTabButtonTemplate")
    CharacterFrameTab5:SetID(5)
end
if CharacterFrameTab5 then
        CharacterFrameTab5:Show()
        PanelTemplates_TabResize(CharacterFrameTab5)
        PanelTemplates_SetNumTabs(CharacterFrame, 5)
    end
    if PanelTemplates_GetSelectedTab(CharacterFrame) == 5 then
        CharacterFrame_ShowSubFrame("MortalUIProgression")
        Rebuild()
    end
end)

local function OnStatsPacket(data)
    if #data < 2 then return end

    local skills = {}
    local skillsStr = data[3]
    if skillsStr and skillsStr ~= "-" then
        for skillPair in string.gmatch(skillsStr, "([^,]+)") do
            local skillId, value = string.match(skillPair, "(%d+)=([%d%.]+)")
            if skillId and value then
                table.insert(skills, { id = tonumber(skillId), value = tonumber(value) })
            end
        end
    end

    StatsOverlay.UpdateStats(
        tonumber(data[1]) or 1,
        tonumber(data[2]) or 0,
        skills,
        { tonumber(data[4]) or 0, tonumber(data[5]) or 0, tonumber(data[6]) or 0, tonumber(data[7]) or 0, tonumber(data[8]) or 0 },
        tonumber(data[9]) or 100,
        tonumber(data[10]) or 0,
        tonumber(data[11]) or 100,
        tonumber(data[12]) or 0,
        tonumber(data[13]) or 0,
        tonumber(data[14]) or 0,
        tonumber(data[15]) or 0,
        tonumber(data[16]) or 0,
        tonumber(data[17]) or 0,
        tonumber(data[18]) or 0,
        tonumber(data[19]) or 0,
        tonumber(data[20]) or 0
    )
end

if MortalPacketHandler then
    MortalPacketHandler:RegisterHandler(MortalPacketHandler.PACKET_TYPES.STATS, OnStatsPacket)
    MortalPacketHandler:RegisterHandler("ATTR_POOL", function(data)
        StatsOverlay.attrPool = tonumber(data[1]) or 0
        if Page:IsShown() then Rebuild() end
    end)
end

local events = CreateFrame("Frame")
events:RegisterEvent("PLAYER_ENTERING_WORLD")
events:RegisterEvent("PLAYER_MONEY")
events:RegisterEvent("UNIT_STATS")
events:RegisterEvent("UNIT_HEALTH")
events:RegisterEvent("UNIT_POWER")
events:RegisterEvent("SKILL_LINES_CHANGED")
events:SetScript("OnEvent", function()
    if Page:IsShown() then Rebuild() end
end)

MortalUIStatsOverlay = StatsOverlay
