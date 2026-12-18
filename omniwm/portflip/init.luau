local function switchToLinux()
    omniwm.invokeFlexCommand("Portflip: Switch to Linux")
end

local function switchToMac()
    omniwm.invokeFlexCommand("Portflip: Switch to Mac")
end

local function switchToNintendo()
    omniwm.invokeFlexCommand("Portflip: Switch to Nintendo Switch")
end

local function switchToTvBox()
    omniwm.invokeFlexCommand("Portflip: Switch to TV box")
end

local function icon(glyph)
    return ui.text{ font = "JetBrainsMonoNL Nerd Font Propo", text = glyph, size = 16, color = "foreground" }
end

function render(ctx)
    return ui.row{
        center = true,
        pad = 4,
        help = "Switch to Linux",
        cursor = "pointer",
        onClick = switchToLinux,
        onRightClick = ui.popout,
        ui.symbol{ name = "arrow.left.arrow.right", size = 15, color = "foreground" },
    }
end

local function choice(glyph, label, action)
    return ui.row{
        w = 250, pad = 8, gap = 10, radius = 6,
        hover = "foreground/0.10",
        cursor = "pointer",
        onClick = action,
        ui.box{ w = 22, center = true, icon(glyph) },
        ui.text{ text = label, color = "foreground" },
    }
end

function popout(ctx)
    return ui.column{
        pad = 6, gap = 2, material = "regular", radius = 10,
        choice("\u{f17c}", "Linux · DisplayPort", switchToLinux),
        choice("\u{f179}", "MacBook Pro · USB-C", switchToMac),
        choice("\u{f11b}", "Nintendo Switch 2 · HDMI 2", switchToNintendo),
        choice("\u{f26c}", "TV box · HDMI 1", switchToTvBox),
    }
end
