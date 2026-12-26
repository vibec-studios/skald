local GROUNDS = { { 0.96, 0.97, 1, 1 }, { 0.72, 0.82, 0.92, 1 }, { 0.45, 0.5, 0.45, 1 }, { 0.02, 0.02, 0.03, 1 } }
local EDGES = { 0, 0.02, 0.03, 0.04, 0.05, 0.07 }
function draw()
    local wide = ui.width / #GROUNDS
    for i, c in GROUNDS do
        local x = (i - 1) * wide
        ui:rect(x, 0, wide, 1080, c, 0)
        for k, edge in EDGES do
            local y = (k - 1) * 176 + 30
            ui:text(x + 30, y + 20, `outline {edge}`, { size = 18, outline = edge })
            ui:text(x + 30, y + 50, "Taken 3 times, 22 is the usual size", { size = 22, outline = edge })
            ui:text(x + 30, y + 96, "Coins 12 / 20", { size = 40, outline = edge })
            ui:text(x + 300, y + 96, "Go on", { size = 40, outline = edge, color = { 1, 0.85, 0.5, 1 } })
            ui:text(x + 30, y + 130, "Dark letters, no shadow", { size = 22, outline = edge, shadow = 0, color = { 0.06, 0.05, 0.03, 1 } })
        end
    end
end
