local combat = require("skald/combat")
local slash = { clip = "slash", damage = 12 }
function hit(f)
    if f.state == "free" then f:action("stagger", "taumeln", { fade = 0.1 }) end
    if f.state == "free" then f.e:play("angriff") end
end
