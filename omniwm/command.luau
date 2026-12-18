omniwm.command("Portflip: Switch to Linux", function()
    omniwm.launch({ "/bin/sh", "-c", 'exec "$HOME/Applications/Portflip.app/Contents/MacOS/portflip" linux' })
end, { fromWidgets = true })
