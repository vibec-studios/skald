local combat = require("skald/combat")
on("anim", function(ev)
    local n = ev.name
    if n == "an" or n ~= "frei" then glow(ev.who) end
end)
on("clip:aus", function() wind() end)
