-- Runs and jumps with the keys of input.toml, and the camera follows
local Hero = component({
    speed = slider(6.5, 1, 20, "m/s"), -- how fast it runs
    jump = slider(3.2, 0.5, 10, "m"), -- how high it jumps while the button is held
    deepest = -3, -- whoever falls below this height begins again at the start
})

function Hero:start()
    self.home = self.object.pos
    self.air, self.asked = 1, 1 -- seconds since it stood, and since the button for a jump
    canvas.follow = self.object
    canvas:jump()
end

function Hero:tick(dt)
    local e = self.object
    -- Slower when it starts, stops or turns, and more so in the air
    local want = input.x * self.speed
    local most = (if e.grounded then 70 else 40) * dt
    local side = e.vel.x + clamp(want - e.vel.x, -most, most)
    local up = e.vel.y

    -- A moment too early or too late still counts as a jump
    self.air = if e.grounded then 0 else self.air + dt
    self.asked = if input:pressed("jump") then 0 else self.asked + dt
    if self.asked < 0.12 and self.air < 0.1 then
        up = math.sqrt(2 * canvas.gravity * self.jump)
        self.asked, self.air, self.rises = 1, 1, true
        e:squash(0.85, 1.15)
        audio:play("jump", { vol = 0.4 })
    elseif self.rises and not input:down("jump") then
        up = math.min(up, up * 0.45) -- let go early, and the jump is a small one
        self.rises = false
    end
    if up <= 0 then self.rises = false end
    if e.thin and input.y < -0.5 then e.drop = true end

    e.vel = v2(side, up)
    if math.abs(input.x) > 0.2 then e.flip = input.x < 0 end
    if self.air > 0.1 then
        e:play(if up > 0 then "jump" else "fall")
    else
        e:play(if math.abs(side) > 0.5 then "run" else "idle")
    end
    if e.pos.y < self.deepest then
        e.vel = v2(0, 0)
        e:teleport(self.home)
        canvas:jump()
    end
end

return Hero
