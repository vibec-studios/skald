-- A lamp that somebody has to light. It burns down, and a slime beside it blows it out.
local Wick = component({
    secs = slider(38, 1, 300, "s"), -- how long it burns
    left = 0, -- how much of that is still there
    calm = slider(6, 0, 30, "s"), -- from here on it flickers and gets small
})
Wick.saves = { "left" }

function Wick:start()
    self.k = 0
    self.object:add("use", { text = "Light", reach = 1.8, offset = v3(0, 1.7, 0),
        free = function() return self.left < self.secs * 0.7 end,
        run = function() self:light() end })
end
function Wick:light()
    self.left = self.secs
    local at = self.object.pos + v2(0, 0.9)
    fx:burst({ kind = "sparks", pos = at, count = 26, spread = 2.4, size = 0.05, life = 0.6, drag = 3,
        color = { 3, 1.7, 0.6, 1 } })
    audio:play("coin", { vol = 0.5, pitch = 0.8 })
    emit("lit", { who = self.object })
end
function Wick:tick(dt)
    if self.left > 0 then
        self.left = math.max(self.left - dt, 0)
        for _, e in world:near(self.object.pos, 1.1, "slime") do
            if e.dissolve == 0 then self.left = 0 end
        end
        if self.left == 0 then
            audio:play("hurt", { vol = 0.3, pitch = 0.6 })
            emit("dark", { who = self.object })
        end
    end
    local want = clamp(self.left / self.calm, 0, 1)
    self.k = damp(self.k, want, 6, dt)
    self.object.glow = 1.7 * self.k
    self.object:light({ power = 1.7 * self.k })
end
return Wick
