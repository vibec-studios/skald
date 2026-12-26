-- Counts in store.coins what a hero has collected. A display with {coins} shows that number: Window > Screens
local Coin = component({
    worth = 1, -- how much it counts
})

function Coin:touched(other)
    if not other or not other:get("hero") then return end
    store.coins = (store.coins or 0) + self.worth
    audio:play("coin", { vol = 0.5 })
    fx:burst({ kind = "sparks", pos = self.object.pos + v2(0, 0.4), count = 14, spread = 3, size = 0.06, life = 0.4,
        color = { 1.6, 1.2, 0.4, 1 } })
    self.object:remove()
end

return Coin
