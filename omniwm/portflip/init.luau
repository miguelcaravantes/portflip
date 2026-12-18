function render(ctx)
    return ui.box{
        w = 30,
        h = 24,
        help = "Switch LG to Linux",
        cursor = "pointer",
        onClick = function()
            omniwm.invokeFlexCommand("Portflip: Switch to Linux")
        end,
        ui.symbol{ name = "display", size = 16, color = "accent" },
    }
end
