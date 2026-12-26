local board, hud, level = require("skald/board"), require("skald/hud"), require("skald/level")
level.shown = true
function start()
    level.gain(40)
    hud.mark("tower", { pos = v3(4, 1.5, -20), icon = "flag", name = "Tower" })
    hud.toast("place", "The gate is open")
    board.note("A note at the side", 30)
end
function draw()
    board.count(12, { at = "top right", icon = "coin" })
    board.count(3, { at = "top right", icon = "lock", text = "of 5" })
    board.hearts(3, 5, { at = "top left" })
    board.clock(83)
    board.bar(0.6, { text = "Health", value = 60 })
    board.keys({ { "move", "Walk" }, { "jump", "Jump" }, { "pause", "Menu" } })
    hud.hint("use", "Talk to Mara")
end
