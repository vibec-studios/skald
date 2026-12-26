local hero = world:find("hero")
function tick(dt)
    hero.vel = v3(0, 0, if time.now < 4 then -1.4 else 0)
end
