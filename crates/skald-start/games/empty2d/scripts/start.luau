-- Belongs to scenes/start.toml. What a hero, a coin and a flag do is in scripts/components/.
-- Where to go from here: skald docs 2d, skald docs building-blocks, skald docs scripting
local board = require("skald/board")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local function again() world:load("start") end

function start()
    -- `store` outlives the scene. Whoever begins the level again begins without coins
    if not world.restored then store.coins = 0 end
end
function tick()
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
end
function draw()
    if #world:components("hero") > 0 then
        board.keys({ { "sides", "Run" }, { "jump", "Jump" }, { "pause", "Menu" } }, { secs = 10 })
    else
        ui:text(ui.width / 2, 300, "Nobody to play yet: drag prefabs/hero into the scene", { size = 34, align = 0.5 })
    end
end
