omniwm.command("Portflip: Switch to Linux", function()
    omniwm.launch({ "/bin/sh", "-c", 'exec "$HOME/Applications/Portflip.app/Contents/MacOS/portflip" linux' })
end, { fromWidgets = true })

omniwm.command("Portflip: Switch to Mac", function()
    omniwm.launch({ "/bin/sh", "-c", 'exec "$HOME/Applications/Portflip.app/Contents/MacOS/portflip" mac' })
end, { fromWidgets = true })

omniwm.command("Portflip: Switch to Nintendo Switch", function()
    omniwm.launch({ "/bin/sh", "-c", 'exec "$HOME/Applications/Portflip.app/Contents/MacOS/portflip" switch' })
end, { fromWidgets = true })

omniwm.command("Portflip: Switch to TV box", function()
    omniwm.launch({ "/bin/sh", "-c", 'exec "$HOME/Applications/Portflip.app/Contents/MacOS/portflip" hdmi1' })
end, { fromWidgets = true })
