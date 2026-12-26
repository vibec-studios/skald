local combat = require("skald/combat")
on("anim", function(ev)
    local n = ev.name
    if n == "on" or n ~= "free" then glow(ev.who) end
end)
on("clip:off", function() wind() end)
