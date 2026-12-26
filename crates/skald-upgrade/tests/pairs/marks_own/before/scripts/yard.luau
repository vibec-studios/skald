local pack = require("skald/pack")
local wolves = {}

function wolves.new(e)
    local w = { e = e, state = "frei" }
    function w:sign(n)
        if n == "an" then
            self.sharp = true
        elseif n == "frei" then
            self.state = "frei"
        end
    end
    function w:dead() return self.state == "tot" end
    return w
end

on("anim", function(ev)
    if ev.name == "aus" then ev.who.w.sharp = false end
    ev.who.w:sign(ev.name)
end)
pack.new({ wolves.new(world:find("wolf")) })
