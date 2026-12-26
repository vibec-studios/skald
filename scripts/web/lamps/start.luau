-- The night watch: all lamps have to burn at the same time before the night is over.
local topdown = require("skald/topdown")
local board = require("skald/board")
local menu = require("skald/menu")
local HEARTS, NIGHT = 4, 150

local who = world:find("hero")
local hero = topdown.new(who, { speed = 5.4 })
local hearts, safe, blow = HEARTS, 0, 0
local state, left = "play", NIGHT

local function again() world:load("start") end
local function ends(as)
    if state ~= "play" then return end
    state = as
    audio:play(if as == "won" then "win" else "hurt")
    emit("over", { how = as, left = left, hearts = hearts })
end
local function burning()
    local n, all = 0, 0
    for _, wick in world:components("wick") do
        all += 1
        if wick.left > 0 then n += 1 end
    end
    return n, all
end

on("stung", function(ev)
    if safe > 0 or hero.safe or state ~= "play" then return end
    hearts, safe = hearts - 1, 1
    local away = who.pos - ev.from
    who.vel = away / math.max(vector.magnitude(away), 0.1) * 9
    who:flash({ 1, 0.3, 0.3 }, 0.25)
    cam:shake(0.3)
    audio:play("hurt", { vol = 0.7 })
    if hearts == 0 then ends("fallen") end
end)
on("lit", function()
    local n, all = burning()
    if n == all then ends("won") end
end)

local function strike()
    blow = 0.32
    hero:hold(0.2, "slash")
    who.vel = hero.dir * 3
    for _, slime in world:components("slime") do
        local way = slime.object.pos - who.pos
        local far = vector.magnitude(way)
        if slime.hp > 0 and far < 1.9 and (far < 0.9 or vector.dot(way / far, hero.dir) > 0.25) then
            slime:hit(who.pos)
            cam:shake(0.12)
        end
    end
end

function tick(dt)
    if input:pressed("pause") then menu.pause({ restart = again }) end
    safe, blow = math.max(safe - dt, 0), math.max(blow - dt, 0)
    if state == "play" then
        left -= dt
        if left <= 0 then ends("late") end
        if input:pressed("attack") and blow == 0 and hero.state ~= "roll" then strike() end
    elseif input:pressed("use") then
        again()
    end
    hero:step(dt, if state == "play" then nil else { x = 0, y = 0 })
end

local TEXT = { won = "The village sleeps", late = "The night is over", fallen = "The watchman has fallen" }
function draw()
    local n, all = burning()
    board.bar(hearts / HEARTS, { at = "bottom left", text = "Watchman", low = 0.3 })
    board.count(`{n} / {all}`, { at = "top right", text = "Lamps" })
    if state == "play" then
        board.clock(math.max(left, 0), { low = 20 })
        board.keys({ { "move", "Walk" }, { "use", "Light a lamp" }, { "attack", "Strike" } }, { secs = 12 })
        return
    end
    ui:text(ui.width / 2, 340, TEXT[state], { size = 72, align = 0.5, color = { 1, 0.93, 0.8, 1 } })
    board.press("use", "Play again")
end
