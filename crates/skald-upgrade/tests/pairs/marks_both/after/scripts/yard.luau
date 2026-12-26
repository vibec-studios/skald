local combat = require("skald/combat")
local act = {}
function act.an(f) f.hot = 1 end
function act.aus(f) f.hot = 0 end

on("anim", function(ev)
    if ev.name == "frei" then ready(ev.who) end
    if act[ev.name] then act[ev.name](ev.who) end
end)
on("clip:drehen_aus", function(ev) ev.f.turning = 0 end)
