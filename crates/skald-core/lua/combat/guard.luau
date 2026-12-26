local G = {}
local REST, BROKEN = 0.3, 0.8
local KEYS = {
    through = 0.25, arc = 120, parry = 0.2, open = 1, bonus = 1.5, clip = "", hit = "", turned = "", sound = "",
}
local POSE, BLOW = "guard", "guard_blow"
local SPARKS = { 5, 2.4, 0.8, 1 }
local BRIGHT = { 9, 5, 1.6, 1 }

local function tell(text) require("skald/ai/blows").harmless[text] = true end
local function known(e, o, called)
    if o.clip == "" and o.hit == "" and o.turned == "" then return end
    local there, why = pcall(e.overlay, e, POSE, nil)
    for _, key in { "clip", "hit", "turned" } do
        if o[key] == "" then continue end
        if not there then
            tell(`{called}: the guard cannot show its clips. {why}`)
        elseif not pcall(e.events, e, o[key]) then
            local way = "Add the clip to the file of the character in anims/, or take the key out of guard"
            tell(`{called}: the guard names the clip {key} = "{o[key]}", and there is none. {way}`)
        else
            continue
        end
        o[key] = ""
    end
end

function G.new(e, raw)
    local called = if e.name ~= "" then e.name else "a fighter"
    local where = `the guard of {called}`
    if type(raw) ~= "table" then error(`{where} has to be a table, such as guard = \{ parry = 0.2 }`, 0) end
    local o = require("skald/parts").options({ keys = KEYS }, raw, where)
    if o.through < 0 or o.through > 1 then error(`{where}.through is a share from 0 to 1`, 0) end
    if o.arc <= 0 or o.arc > 360 then error(`{where}.arc is an angle from 1 to 360 degrees`, 0) end
    known(e, o, called)
    return { o = o, held = false, rest = 0, again = 0, since = nil }
end

local function put(f, slot, clip, fade)
    if clip == "" or not f.e.alive then return end
    f.e:overlay(slot, clip, { fade = fade })
end
function G.settle(f)
    local b = f.block
    local up = b.held and f:ready() and time.now >= b.again
    if up == f.guarding then return end
    f.guarding = up
    if up then
        put(f, POSE, b.o.clip, 0.08)
    elseif b.o.clip ~= "" and f.e.alive then
        f.e:overlay(POSE, nil, { fade = 0.15 })
    end
end
function G.hold(f, on)
    local b = f.block
    if on and not b.held then
        b.since = if time.now >= b.rest then time.now else nil
    elseif not on and b.held then
        b.rest = time.now + REST
    end
    b.held = on
    G.settle(f)
end

local function during(by, act) return by ~= nil and by.e.alive and by.act == act end
local function before(f, by, act, dir)
    local way = flat(if during(by, act) then by.e.pos - f.e.pos else -dir)
    local far = vector.magnitude(way)
    if far < 0.01 then return during(by, act) end
    if not during(by, act) and far < 0.3 * vector.magnitude(dir) then return false end
    local ahead = vector.normalize(flat(f.e.forward))
    local angle = math.deg(math.acos(clamp(vector.dot(way / far, ahead), -1, 1)))
    return angle <= f.block.o.arc / 2 + 0.01
end

local function sparks(pos, dir, count, colour)
    fx:burst({
        kind = "sparks",
        pos = pos,
        count = count,
        vel = UP - dir * 1.5,
        spread = 3,
        size = 0.006,
        life = 0.5,
        gravity = 8,
        color = colour,
    })
end
local function sound(f, pos, vol, pitch)
    local name = f.block.o.sound
    if name ~= "" then audio:play(name, { pos = pos, vol = vol, pitch = pitch }) end
end

local function turn_away(f, by, act, pos, dir)
    local o, opens = f.block.o, during(by, act)
    time:hitstop(0.12)
    cam:shake(0.35)
    sparks(pos, dir, 70, BRIGHT)
    fx:ring({ pos = f.e.pos, from = 0.3, to = 2, width = 0.4, life = 0.3, color = { 3, 2.4, 1.2, 1 } })
    sound(f, pos, 1, 1.15)
    put(f, BLOW, if o.turned ~= "" then o.turned else o.hit, 0.04)
    if opens then
        by.e:attack_end()
        by.hits, by.act, by.turning = {}, nil, 0
        by.state, by.free = "stagger", false
        by.opened, by.bonus = time.now + o.open, o.bonus
    end
    emit("parried", { f = f, by = by, act = act, pos = pos, dir = dir, opens = opens })
    if opens then
        local push = flat(by.e.pos - f.e.pos)
        push = if vector.magnitude(push) > 0.01 then vector.normalize(push) else v3()
        emit("stagger", { f = by, by = f, act = act, push = push })
    end
end

function G.meet(f, by, act, pos, dir)
    G.settle(f)
    if not f.guarding or not before(f, by, act, dir) then return nil end
    local b = f.block
    if act.parry ~= false and b.since and time.now - b.since <= b.o.parry + 1e-4 then
        turn_away(f, by, act, pos, dir)
        return "parried"
    end
    return if act.guard == false then nil else "guarded"
end
function G.catch(f, pos, dir)
    time:hitstop(0.04)
    cam:shake(0.15)
    sparks(pos, dir, 16, SPARKS)
    sound(f, pos, 0.7, 0.95)
    put(f, BLOW, f.block.o.hit, 0.04)
end
function G.broken(f)
    f.block.again = time.now + BROKEN
    G.settle(f)
end

return G
