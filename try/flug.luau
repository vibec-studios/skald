-- scene: weltenflug
-- time: 130
-- Fliegt einmal ganz durchs Tal. Unterwegs müssen die Leute gehen, und wer in der Gasse stehen bleibt, muss winken.
local story = require("skald/story")
local flog, gewinkt = false, false
local weg, vorher = {}, {}

return function()
    for _, e in world:all("mensch") do
        local p = flat(e.pos)
        weg[e.name] = (weg[e.name] or 0) + (if vorher[e.name] then dist(p, vorher[e.name]) else 0)
        vorher[e.name] = p
        gewinkt = gewinkt or e.clip == "winken"
    end
    if story.active then
        flog = true
        return {}
    end
    if not flog then return {} end
    local gingen = 0
    for _, m in weg do
        if m > 20 then gingen += 1 end
    end
    if gingen < 15 then fail(`Nur {gingen} Leute sind gegangen`) end
    if not gewinkt then fail("In der Gasse blieb niemand stehen, um zu winken") end
    pass(`Einmal durchs Tal, {gingen} Leute waren unterwegs`)
    return {}
end
