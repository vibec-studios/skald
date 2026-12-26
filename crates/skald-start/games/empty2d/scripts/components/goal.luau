-- The end of the level: a hero who gets here has won
local Goal = component({
    coins = 0, -- so many coins it asks for
    next = "", -- name of the scene that follows. Empty: this one begins again
})

function Goal:touched(other)
    if self.won or not other or not other:get("hero") then return end
    local missing = self.coins - (store.coins or 0)
    if missing > 0 then
        self.text = if missing == 1 then "One coin is missing" else `{missing} coins are missing`
        go(function()
            wait(2)
            if not self.won then self.text = nil end
        end)
        return
    end
    self.won, self.text = true, "You made it"
    audio:play("win")
    emit("won", { coins = store.coins or 0 })
    go(function()
        wait(3)
        world:load(if self.next == "" then world.scene else self.next)
    end)
end

function Goal:draw()
    if self.text then ui:text(ui.width / 2, 380, self.text, { size = 64, align = 0.5, shadow = 0.8 }) end
end

return Goal
