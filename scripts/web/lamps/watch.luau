-- scene: start
-- time: 150
-- Goes from lamp to lamp, fights what comes near, and wants all of them to burn.
local hero = world:find("hero")
local ORDER = { "lamp_gate", "lamp_west", "lamp_south", "lamp_east", "lamp_middle" }
local WAY = {
    lamp_gate = { { 27, 9 } },
    lamp_west = { { 27, 18 }, { 16, 18.4 }, { 11, 20 } },
    lamp_south = { { 16, 18.4 }, { 25, 20 }, { 27, 29 } },
    lamp_east = { { 29, 24 }, { 31, 19.4 }, { 38.5, 19 }, { 43, 20 } },
    lamp_middle = { { 38.5, 19 }, { 28, 19 } },
}
local at, step, wait_, since = 1, 1, 0, 0

on("over", function(ev)
    if ev.how == "won" then pass(`all lamps burn, {math.floor(ev.left)} s left`) else fail(ev.how) end
end)

return function(dt)
    wait_ -= dt
    since += dt
    if since > 40 then fail(`stuck before {ORDER[at]} at {hero.pos.x}, {hero.pos.y}`) end
    for _, foe in world:near(hero.pos, 2.6, "slime") do
        if foe.dissolve > 0 then continue end
        local way = foe.pos - hero.pos
        local far = vector.magnitude(way)
        way = way / math.max(far, 0.01)
        if far < 1.7 and wait_ <= 0 then
            wait_ = 0.36
            return { x = way.x, y = way.y, attack = true }
        end
        local k = if far < 1.2 then -1 elseif far > 1.5 then 1 else 0
        return { x = way.x * k, y = way.y * k }
    end
    local lamp = world:find(ORDER[at])
    local goal = WAY[ORDER[at]][step]
    local d = (if goal then v2(goal[1], goal[2]) else lamp.pos + v2(0, -0.9)) - hero.pos
    local far = vector.magnitude(d)
    if goal then
        if far < 0.6 then step += 1 end
        return { x = d.x / far, y = d.y / far }
    end
    if lamp:get("wick").left > 0 then
        at, step, since = math.min(at + 1, #ORDER), 1, 0
        return {}
    end
    if far > 0.25 then return { x = d.x / far, y = d.y / far } end
    if wait_ > 0 then return { y = 0.2 } end
    wait_ = 0.5
    return { y = 0.2, use = true }
end
