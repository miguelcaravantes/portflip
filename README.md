# Portflip

Switch one LG UltraGear 45GX950A-B between Linux (DisplayPort) and an Apple Silicon Mac (USB-C). Rust and [Rune](https://github.com/anomalyco/rune). No network service.

Left-click the tray or menu bar icon to send the display to the other computer. Right-click for explicit inputs and Quit. Selecting the already-active input can cause a brief black screen. These commands switch the video input, not keyboard or mouse pairing.

## Linux

Install Rust and `ddcutil` with user access to the monitor. Check `ddcutil --mfg GSM --model 'LG ULTRAGEAR+' getvcp f5 --terse` before installing. Use with one matching display only.

```sh
cargo build --release --locked
install -Dm755 target/release/portflip ~/.local/bin/portflip
~/.local/bin/portflip status
```

Run `portflip` without arguments for the tray. The CLI accepts `linux`, `mac`, `status`, and `toggle`. If the display stops responding, use the joystick to return to DisplayPort.

### Hyprland (Lua)

Add once to `~/.config/hypr/hyprland.lua`:

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd(os.getenv("HOME") .. "/.local/bin/portflip")
end)
hl.bind("CTRL + ALT + S", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.local/bin/portflip toggle"))
```

### DMS / DankBar

The system tray works by itself. For a separate toggle button, copy `dms/Portflip` into `~/.config/dms/plugins/`, enable Portflip under Plugins, then add Portflip to the desired DankBar section. The button calls `~/.local/bin/portflip toggle` and works without the tray.

## Apple Silicon macOS

Install Xcode Command Line Tools and current stable Rust. Use a recent [m1ddc](https://github.com/waydabber/m1ddc) with `display list all` and `serial=` support. To build it locally without sudo, from the Portflip folder:

```sh
mkdir -p "$HOME/.local/bin"
export PATH="$HOME/.local/bin:$PATH"
work=$(mktemp -d)
git clone --depth 1 https://github.com/waydabber/m1ddc "$work/m1ddc"
make -C "$work/m1ddc"
install -m 755 "$work/m1ddc/m1ddc" "$HOME/.local/bin/m1ddc"
m1ddc display list all
sh macos/install.sh
```

The installer builds and opens `~/Applications/Portflip.app` with a bundled copy of m1ddc. Add the app to Login Items for autostart. **Control + Option + S** sends the monitor to Linux while the app is running. Unlike Linux, macOS uses explicit destinations, not F5 polling. To test the command without the app running:

```sh
~/Applications/Portflip.app/Contents/MacOS/portflip linux
```

The Mac must see one `LG ULTRAGEAR+` with an alphanumeric serial. A successful m1ddc write is not proof that the image changed; check visually. Use the Linux shortcut or the joystick to return to USB-C.

### OmniWM

Merge `omniwm/command.luau` into `~/.config/omniwm/init.luau` without replacing existing commands. This adds **Portflip: Switch to Linux** to the command palette. For a separate bar button, copy `omniwm/portflip` to `~/.config/omniwm/shell/widgets/portflip`, reload OmniWM, and add the widget to the active style under Styles & Widgets → Bar. Requires [Flex commands from widgets](https://omniwm.app/omnishell/reference/services/#flex-commands). The button runs the installed binary independently of the menu bar.

## Hardware and checks

The [LG-specific protocol](https://github.com/rockowitz/ddcutil/wiki/Switching-input-source-on-LG-monitors) writes F4 from source 0x50: D0 for DisplayPort and D1 for USB-C. On this unit, F5 reads 1 or 2 respectively; 60 always reported DisplayPort. Linux confirms the new input with F5. Do not assume the same mapping on another model.

`cargo test --locked` tests readback and Mac display selection without switching inputs. `cargo clippy --locked --all-targets -- -D warnings` checks the host build.
