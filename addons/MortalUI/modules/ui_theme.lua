-- ==================================================
-- Project Mortal Warcraft
-- Feature: Shared Mortal theme (client-side)
-- Description: One gold/dark visual language for every MortalUI
--              surface. Loaded first via embeds.xml; other modules
--              call MortalUITheme helpers. Safe no-op if reloaded.
-- Spec: 15-ui-client.md
-- ==================================================

if MortalUITheme then return end

local Theme = {}

-- Palette (mirrors the Atlas/site: obsidian, gold, ember)
Theme.colors = {
    gold        = { 0.91, 0.71, 0.30 },  -- #E8B64C
    goldBright  = { 1.00, 0.84, 0.00 },  -- #FFD700
    parchment   = { 0.91, 0.86, 0.75 },
    panelBg     = { 0.05, 0.05, 0.08, 0.96 },
    panelEdge   = { 0.35, 0.27, 0.12 },
    red         = { 1.00, 0.24, 0.24 },
    yellow      = { 1.00, 0.85, 0.00 },
    green       = { 0.45, 0.84, 0.45 },
    blue        = { 0.40, 0.60, 1.00 },
    grey        = { 0.62, 0.64, 0.68 },
}

Theme.fonts = {
    title = "GameFontNormalLarge",
    subtitle = "GameFontNormal",
    body = "GameFontHighlightSmall",
}

--- Apply the Mortal panel look: dark backdrop, gold-trim edge.
--- @param frame Frame
--- @param opts table|nil { red=bool, blue=bool, alpha=number }
function Theme.ApplyPanel(frame, opts)
    if not frame or not frame.SetBackdrop then return frame end
    opts = opts or {}
    frame:SetBackdrop({
        bgFile = "Interface\\DialogFrame\\UI-DialogBox-Background",
        edgeFile = "Interface\\DialogFrame\\UI-DialogBox-Border",
        tile = true,
        tileSize = 32,
        edgeSize = 16,
        insets = { left = 4, right = 4, top = 4, bottom = 4 },
    })
    local a = opts.alpha or 0.96
    frame:SetBackdropColor(0.05, 0.05, 0.08, a)
    local r, g, b = 0.55, 0.42, 0.18
    if opts.red then r, g, b = 0.62, 0.16, 0.16 end
    if opts.blue then r, g, b = 0.20, 0.32, 0.62 end
    if opts.green then r, g, b = 0.18, 0.50, 0.30 end
    frame:SetBackdropBorderColor(r, g, b, 1)
    return frame
end

--- Gold title text for a panel header.
function Theme.Title(parent, text, yOffset)
    local fs = parent:CreateFontString(nil, "OVERLAY", Theme.fonts.title)
    fs:SetPoint("TOP", parent, "TOP", 0, yOffset or -14)
    fs:SetText(text or "")
    fs:SetTextColor(1.0, 0.84, 0.30)
    return fs
end

--- Section header (small gold caps) inside scroll content.
function Theme.SectionHeader(parent, text)
    local fs = parent:CreateFontString(nil, "OVERLAY", "GameFontNormal")
    fs:SetText(text or "")
    fs:SetTextColor(0.95, 0.82, 0.35)
    return fs
end

--- Style a tab button: returns .bg/.text so owners can recolor on select.
function Theme.TabButton(parent, name, width, height)
    local tab = CreateFrame("Button", nil, parent)
    tab:SetWidth(width or 120)
    tab:SetHeight(height or 28)
    local bg = tab:CreateTexture(nil, "BACKGROUND")
    bg:SetAllPoints()
    bg:SetColorTexture(0.10, 0.09, 0.12, 1)
    tab.bg = bg
    local text = tab:CreateFontString(nil, "OVERLAY", "GameFontNormalSmall")
    text:SetPoint("CENTER")
    text:SetText(name)
    text:SetTextColor(0.82, 0.80, 0.74)
    tab.text = text
    tab:SetScript("OnEnter", function()
        if not tab.selected then bg:SetColorTexture(0.22, 0.17, 0.10, 1) end
    end)
    tab:SetScript("OnLeave", function()
        if not tab.selected then bg:SetColorTexture(0.10, 0.09, 0.12, 1) end
    end)
    return tab
end

function Theme.SelectTab(tab, on)
    tab.selected = on
    if on then
        tab.bg:SetColorTexture(0.35, 0.26, 0.10, 1)
        tab.text:SetTextColor(1.0, 0.84, 0.30)
    else
        tab.bg:SetColorTexture(0.10, 0.09, 0.12, 1)
        tab.text:SetTextColor(0.82, 0.80, 0.74)
    end
end

--- status-colored text helper: returns "|cff..." prefix + suffix.
function Theme.ColorFor(kind)
    if kind == "red" then return "|cFFFF3C3C", "|r" end
    if kind == "green" then return "|cFF72D572", "|r" end
    if kind == "gold" then return "|cFFE8B64C", "|r" end
    if kind == "blue" then return "|cFF6699FF", "|r" end
    if kind == "grey" then return "|cFF9FA3A8", "|r" end
    return "|cFFFFFFFF", "|r"
end

MortalUITheme = Theme
