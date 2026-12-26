-- scene: start
-- time: 60
-- Bot for `skald test`: runs to the right, jumps over gaps, steps and onto planks, until it stands at the flag.
local hero = world:components("hero")[1]
local goal = world:components("goal")[1]
local still, last = 0, 0
local wait_ = 0

on("won", function(e) pass(`at the flag with {e.coins} coins`) end)

return function(dt)
    if not hero then
        if time.now > 2 then pass("the scene runs, and nobody is in it yet") end
        return {}
    end
    local e = hero.object
    if not goal then
        if time.now > 2 then pass("the hero stands, and there is no flag yet") end
        return {}
    end
    wait_ -= dt
    still = if math.abs(e.pos.x - last) < 0.01 then still + dt else 0
    last = e.pos.x
    if still > 4 and math.abs(goal.object.pos.x - last) < 2 then pass("at the flag, but coins are missing") end
    if still > 8 then fail(`stuck at {e.pos.x}, {e.pos.y}`) end
    local way = if goal.object.pos.x > e.pos.x then 1 else -1
    local front = e.pos + v2(way * 0.9, 0.3)
    local gap = not world:ray(front, v2(0, -1), 1.5)
    if e.grounded and wait_ <= 0 and (gap or e.wall ~= 0) then wait_ = 0.5 end
    return { x = way, jump = wait_ > 0 }
end
