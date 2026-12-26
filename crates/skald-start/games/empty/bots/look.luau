-- scene: start
-- time: 10
-- Bot for `skald test`: turns the view and looks whether the cube is still where it belongs, as long as there is one.
local cube, player = world:find("cube"), require("skald/player")
return function()
    if time.now > 3 then
        local circles = cube and not player.list[1]
        if circles and not cube.alive then fail("the cube is gone") end
        if circles and vector.magnitude(cam.target - cube.pos) > 2 then fail("the camera does not look at the cube") end
        pass(if circles then "the cube floats and the camera turns around it" else "the scene runs")
    end
    return { look_x = 1 }
end
