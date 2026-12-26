local combat = require("skald/combat")
local slash = { clip = "slash", damage = 12 }
function hit(f)
    if f.state == "frei" then f:action("taumeln", "taumeln", { fade = 0.1 }) end
    if f.state == "frei" then f.e:play("angriff") end
end
