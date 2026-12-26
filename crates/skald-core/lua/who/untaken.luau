local who = require("skald/who")

local function called(e) return if e.name ~= "" then `'{e.name}'` else "a thing without a name" end
local function metres(x) return `{math.floor(x * 10 + 0.5) / 10} m` end
local function step(x, y)
    local function round(v) return math.floor(v * 10 + 0.5) / 10 end
    return `a step towards it first: skald press --move "{round(x)};{round(y)}" --frames 6`
end
local function towards(p, d)
    local way = d / math.max(vector.magnitude(d), 0.01)
    if canvas.active then return step(way.x, way.y) end
    if p.yaw then
        local by = wrap(yaw_to(v3(), d) - p.yaw)
        local side = if by > 0 then "left" else "right"
        return `turn the view {math.floor(math.abs(by) + 0.5)} degrees to the {side} first`
    end
    local ahead = flat(cam.target - cam.pos)
    ahead = if vector.magnitude(ahead) > 0.01 then vector.normalize(ahead) else v3(0, 0, -1)
    return step(vector.dot(way, vector.cross(ahead, UP)), vector.dot(way, ahead))
end

return function(p, all)
    local off = who.off(p)
    if off then return off end
    local top, score = nil, math.huge
    for _, u in all do
        local d = u.at - p.e.pos
        local side = if canvas.active then v2(d.x, d.y) else flat(d)
        local far = vector.magnitude(side)
        local up = if canvas.active then 0 else d.y
        local s = math.max(far - u.reach, 0) * 10 + math.max(math.abs(up) - 2.2, 0) * 10 + far
        if s < score then
            top, score = { u = u, d = side, far = far, up = up }, s
        end
    end
    if not top then return "nothing in this scene can be used, no object has the component use" end
    local u, me = top.u, called(p.e)
    local near = `the nearest thing to use is {called(u.e)}`
    if top.far > u.reach then
        return `{near}, {metres(top.far)} from {me}, and it is used from at most {metres(u.reach)}`
    elseif math.abs(top.up) > 2.2 then
        return `{near}, but it is {metres(math.abs(top.up))} {if top.up > 0 then "above" else "below"} {me}`
    elseif u.off then
        return `{near}, but its component use is switched off`
    elseif u.done then
        return `{near}, but it works only once and has been used`
    elseif not u.free then
        return `{near}, but its function free does not let {me} use it now`
    end
    return `{near}, {metres(top.far)} away, but {me} does not look at it: {towards(p, top.d)}`
end
