-- scene: models
-- time: 20
-- Bot for `skald test`: the models from stock stand there, loose ones stay where they were put, the door opens.
local pressed = false
local names = { "hut", "well", "tree", "tower", "bridge", "container", "drum", "scaffold", "banner" }
-- Loose crates and the height they were put at
local loose = { crate = 0, crate_flat = 0.9, crate_2 = 0.145 }

return function(dt)
    for _, name in names do
        if not world:find(name) then fail(`{name} is missing`) end
    end
    if time.now < 4 then return {} end
    for name, y in loose do
        local e = world:find(name)
        if not e then fail(`{name} is missing`) end
        if math.abs(e.pos.y - y) > 0.1 then fail(`{name} should rest at {y} m and is at {e.pos.y} m`) end
    end
    if not pressed then
        pressed = true
        return { use = true }
    end
    local door = world:find("door/stock_door_leaf"):get("door")
    if not door then fail("the door cannot be opened") end
    if door.k > 0.99 then pass("models from stock stand, loose ones rest, the door opens") end
    return {}
end
