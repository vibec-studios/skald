local U = require("skald/ui")
local R = {}

local function away() input:cursor(false) end
local function scene(name)
    away()
    store._under_way = true
    world:load(name)
end
local function settings_page()
    U.covered = true
    require("skald/menu").settings({ live = time.scale > 0, closed = function() U.covered = false end })
end
local function screen(name)
    if not U.shown(name) then require("skald/ui/opens").open(name) end
end
local DOES = {
    close = function() U.close() end,
    restart = function()
        away()
        _screens.again()
    end,
    new_game = function(name)
        away()
        _screens.fresh(name, true)
    end,
    continue_game = function()
        local save = require("skald/save")
        local last = save.latest()
        if not last then return end
        away()
        save.load(last.slot)
    end,
    main_menu = function()
        away()
        _screens.fresh(nil, false)
    end,
    settings = settings_page,
    quit = function() world:quit() end,
}
local OF = { scene = scene, screen = screen, new_game = DOES.new_game }

function R.find(name)
    if DOES[name] then return DOES[name] end
    local what, of = string.match(name, "^([%a_]+):(.+)$")
    local f = OF[what]
    return if f then function() f(of) end else nil
end

return R
