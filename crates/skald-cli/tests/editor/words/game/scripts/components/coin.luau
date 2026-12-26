local health = require("skald/health")
local Coin = component({
    worth = 1, -- how many coins it counts for
    reach = slider(1.2, 0.2, 5, "m"), -- how close one has to come
})

function Coin:tick(dt)
    self.object.local_yaw += 120 * dt

end

return Coin
