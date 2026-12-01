-- 3.3.5a compatibility shims for retail API names used by the UI modules.
if not C_ChatInfo then
    C_ChatInfo = {}
    C_ChatInfo.RegisterAddonMessagePrefix = function(prefix)
        if RegisterAddonMessagePrefix then RegisterAddonMessagePrefix(prefix) end
    end
    C_ChatInfo.SendAddonMessage = function(prefix, text, channel, target)
        if SendAddonMessage then SendAddonMessage(prefix, text, channel, target) end
    end
end
if not C_Timer then
    C_Timer = {}
    C_Timer.After = function(seconds, callback)
        local frame = CreateFrame("Frame")
        local elapsed = 0
        frame:SetScript("OnUpdate", function(self, delta)
            elapsed = elapsed + delta
            if elapsed >= seconds then
                self:SetScript("OnUpdate", nil)
                callback()
            end
        end)
    end
end
