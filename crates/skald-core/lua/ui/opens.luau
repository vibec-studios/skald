local U = require("skald/ui")
local O = {}

local EMPTY = { number = 0, boolean = false, string = "", table = {} }
local titles, ends, menus = {}, {}, {}
local DARK = 0.7

local function any(names)
    for name in names do
        if U.shown(name) then return true end
    end
    return false
end
local function values(name, event)
    local kinds, saved = data("screens/" .. name).preview or {}, nil
    return setmetatable({}, {
        __index = function(_, key)
            local v = if event then event[key] else nil
            if v == nil then v = store[key] end
            if v == nil and key == "saved" then
                if saved == nil then saved = require("skald/save").latest() ~= nil end
                v = saved
            end
            return if v == nil then EMPTY[type(kinds[key])] else v
        end,
    })
end
function O.open(name, event) U.show(name, U.screen(name, { values = values(name, event) })) end

local function display(name)
    if U.shown(name) then return end
    local all = values(name)
    U.show(name, U.screen(name, { values = function() return if any(titles) then nil else all end }))
end
local function title(name)
    local build, o = U.screen(name, { values = values(name) })
    local closed = o.closed
    o.dim = o.dim or DARK
    function o.closed()
        store._under_way = true
        if closed then closed() end
    end
    titles[name] = true
    U.show(name, build, o)
end
local function pressed(list)
    local top = U.focus.top()
    if top and menus[top.name] and top.l.o.back == nil and input:pressed(list[top.name]) then
        U.hide(top.name)
        input:seize()
        return
    end
    if any(titles) or any(ends) or any(menus) or top and top.l.o.back ~= false then return end
    for name, action in list do
        if input:pressed(action) then
            menus[name] = true
            O.open(name)
            input:seize()
            return
        end
    end
end
local function given(word) return type(word) == "string" and word ~= "" end

function O.start(names)
    local first = world.scene == _screens.first() and not store._under_way and not world.restored
    local actions = {}
    for _, name in names do
        local head = data("screens/" .. name).screen
        if head.start then display(name) end
        if head.begin and first then title(name) end
        if given(head.action) then actions[name] = head.action end
        if given(head.event) then
            on(head.event, function(event)
                if any(titles) or any(ends) then return end
                ends[name] = true
                O.open(name, if type(event) == "table" then event else nil)
            end)
        end
    end
    if any(titles) then
        on_draw(function()
            if any(titles) then _screens.wipe() end
        end, 49)
    end
    if next(actions) then on_tick(function() pressed(actions) end, -950) end
end

return O
