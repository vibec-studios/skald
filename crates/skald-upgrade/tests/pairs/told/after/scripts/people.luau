local folk = require("skald/crowd")
function go(e, path, o)
    o.punkte = path
    return folk.walk(e, o)
end
