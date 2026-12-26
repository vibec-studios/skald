local board = require("skald/board")
local GROUNDS = { { 0.96, 0.97, 1, 1 }, { 0.02, 0.02, 0.03, 1 }, { 0.98, 0.76, 0.34, 1 }, { 0.45, 0.5, 0.45, 1 } }
function start()
    if store.old then board.style.outline = 0 end
end
function draw()
    local wide = ui.width / #GROUNDS
    for i, c in GROUNDS do
        local x = (i - 1) * wide
        ui:rect(x, 0, wide, 1080, c, 0)
        local function o(y, more)
            more.x, more.y, more.key = x + 40, y, `c{i}{y}`
            return more
        end
        board.count(12, o(60, { icon = "coin", text = "of 20" }))
        board.count(348, o(130, { icon = "star" }))
        board.count(7, o(200, { text = "keys left" }))
        board.hearts(2.5, 5, o(270, {}))
        board.clock(83, o(350, {}))
        board.clock(6.4, o(430, {}))
        board.bar(0.6, o(530, { text = "Health", value = 60, w = 300 }))
        board.bar(0.2, o(610, { text = "Air", value = 20, low = 0.3, w = 300 }))
        ui:text(x + 40, 740, "ui:text without anything", { size = 20 })
        ui:text(x + 40, 790, "ui:text with an outline", { size = 20, outline = 0.07 })
        ui:label(x + 40, 850, "A label with <icon:heart> and <key:use>", { size = 20, outline = 0.07 })
        ui:label(x + 40, 900, "The same in small", { size = 14, outline = 0.07 })
        ui:icon("bolt", x + 40, 940, 60, { 0.98, 0.76, 0.34, 1 }, 0.8, 0.07)
        ui:icon("bolt", x + 130, 940, 60, { 0.98, 0.76, 0.34, 1 }, 0.8)
    end
end
