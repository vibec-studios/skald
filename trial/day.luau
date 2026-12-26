local EDGES = { 0, 0.03, 0.05, 0.07 }
function draw()
    for k, edge in EDGES do
        local x = 60 + (k - 1) * 460
        for i, y in { 90, 330, 560, 800 } do
            ui:text(x, y, `outline {edge}`, { size = 22, outline = edge })
            ui:text(x, y + 44, "Taken 3 times", { size = 30, outline = edge })
            ui:text(x, y + 76, "The gate is open", { size = 20, outline = edge, color = { 0.92, 1, 0.95, 0.9 } })
        end
    end
end
