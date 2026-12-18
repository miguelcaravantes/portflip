# Portflip

Switch one LG UltraGear 45GX950A-B between Linux (DisplayPort) and an Apple Silicon Mac (USB-C). Rust and [Rune](https://github.com/anomalyco/rune). No network service.

Left-click the tray or menu bar icon to send the display to the other computer. Right-click for explicit inputs and Quit. Selecting the already-active input can cause a brief black screen. By default only the video input changes. Enable Logitech switching below to move the keyboard and mouse too.

## Logitech Easy-Switch (optional)

Pair the MX Master 4 and MX Mechanical Mini (including the Mac edition) to the Mac on **channel 1** and Linux on **channel 2**. Run OpenLogi 0.9.0 with its agent on both computers. Portflip uses `openlogi` on Linux and `/opt/homebrew/bin/openlogi` on macOS. Verify `openlogi api devices` lists the devices, then enable on each machine:

```sh
mkdir -p ~/.config/portflip
touch ~/.config/portflip/logitech
```

The widgets, shortcuts, tray and CLI share the same switch action. After the display command succeeds, Portflip sends the online mouse first, then the keyboard, using OpenLogi’s zero-based host numbers. It only moves devices connected to the computer initiating the switch. It cannot pull devices back from another host. No pairing data is changed. If a device misses a switch, use its physical Easy-Switch button. Delete `~/.config/portflip/logitech` for monitor-only switching.

## Follow the IQUNIX Magi75 (optional)

This uses the keyboard as the trigger. Tap **Fn + 1** for the Mac (BT1) or **Fn + 4** for Linux (2.4 GHz receiver). Only the LG and MX Master 4 follow. The MX Mechanical Mini stays put. The bar icons, tray and shortcuts still work independently of the IQUNIX and keep their original Logitech behavior.

1. Install Portflip and enable Logitech switching on both computers. Pair the MG75 to Mac BT1 and plug its receiver into Linux.
2. Install `linux/70-portflip-iqunix.rules` in `/etc/udev/rules.d/` as root, then run `udevadm trigger --subsystem-match=hidraw`. It grants the desktop user access to the receiver’s boot keyboard and VIA interfaces (the same key data the `input` group already exposes). Portflip only checks whether reports are all zeros and asks for the VIA protocol version; it never stores or sends key contents.
3. Create `~/.config/portflip/peer` (mode 600) on both computers, with the same secret on both:

   ```ini
   listen = <this computer's private address>:47815
   peer = <the other computer's private address>:47815
   secret = <random string, 32+ characters, e.g. from `openssl rand -hex 24`>
   ```

   Use addresses on a private network such as Tailscale, and use the IP address if the name resolves to another network. Restart Portflip on both. Delete the file to disable.

The computer the IQUNIX arrives at detects it locally: a new BT1 connection on the Mac, or a release burst followed by a live VIA reply from the receiver on Linux. It switches the LG itself right away and asks the other Portflip, which still holds the mouse, to send the MX Master 4 over. Leaving, sleep and battery loss send the same release burst but no arrival, so they never switch anything. Waking up where the keyboard already was doesn't switch either. Only the shared secret and one command cross the network, never keystrokes. If the other computer doesn't answer, the monitor still switches and a notification explains why the mouse didn't follow.

Both Portflips must be running. The mouse can only be moved by the computer it is connected to. On the Mac, run Portflip from the LaunchAgent with `StandardErrorPath` set to keep a log.

## Linux

Install Rust and `ddcutil` with user access to the monitor. Check `ddcutil --mfg GSM --model 'LG ULTRAGEAR+' getvcp f5 --terse` before installing. Use with one matching display only.

```sh
cargo build --release --locked
install -Dm755 target/release/portflip ~/.local/bin/portflip
~/.local/bin/portflip status
```

Run `portflip` without arguments for the tray. The CLI accepts `linux`, `mac`, `switch` (Nintendo Switch 2 on HDMI 2), `hdmi1` (TV box), `status`, and `toggle`. If the display stops responding, use the joystick to return to DisplayPort.

### Hyprland (Lua)

Add once to `~/.config/hypr/hyprland.lua`:

```lua
hl.on("hyprland.start", function()
    hl.exec_cmd(os.getenv("HOME") .. "/.local/bin/portflip")
end)
hl.bind("CTRL + ALT + code:47", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.local/bin/portflip toggle"))
```

### DMS / DankBar

The system tray works by itself. For a standalone button, copy `dms/Portflip` into `~/.config/dms/plugins/`, enable Portflip under Plugins, then add Portflip to the desired DankBar section. Click the swap icon to switch to the Mac. Right-click to choose Mac, Linux, the Nintendo Switch 2 on HDMI 2, or a TV box on HDMI 1. The widget runs `~/.local/bin/portflip` without needing the tray.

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

The installer builds and opens `~/Applications/Portflip.app` with a bundled copy of m1ddc. Add the app to Login Items for autostart. **Control + Option + the key where US QWERTY has `;`** (S on Dvorak) sends the monitor to Linux while the app is running. The Hyprland example above binds the same physical key (`code:47`). Unlike Linux, macOS uses explicit destinations, not F5 polling. To test the command without the app running:

```sh
~/Applications/Portflip.app/Contents/MacOS/portflip linux
```

The Mac must see one `LG ULTRAGEAR+` with an alphanumeric serial. A successful m1ddc write is not proof that the image changed; check visually. Use the Linux shortcut or the joystick to return to USB-C.

### OmniWM

Merge `omniwm/command.luau` into `~/.config/omniwm/init.luau` without replacing existing commands. This adds commands for both inputs to the command palette. Copy `JetBrainsMonoNLNerdFontPropo-Regular.ttf` into `~/.config/omniwm/shell/fonts/` and `omniwm/portflip` to `~/.config/omniwm/shell/widgets/portflip`. Reload OmniWM and add the widget to the active style under Styles & Widgets → Bar. Requires [Flex commands from widgets](https://omniwm.app/omnishell/reference/services/#flex-commands).

Click the swap icon to switch to Linux. Right-click to choose Linux, the Mac, the Nintendo Switch 2, or the TV box, including switching the LG back to USB-C from the MacBook's built-in display. The widget works independently of the menu bar. The icon doesn't show which input is active; neither widget polls the monitor.

## Hardware and checks

The [LG-specific protocol](https://github.com/rockowitz/ddcutil/wiki/Switching-input-source-on-LG-monitors) writes F4 from source 0x50: D0 for DisplayPort and D1 for USB-C. On this unit, F5 reads 1 or 2 respectively; 60 always reported DisplayPort. HDMI 1 is 90 and HDMI 2 is 91, but F5 keeps reporting 1 while HDMI 2 is shown, so HDMI switches are sent without confirmation and the Logitech devices stay put. If the console is off, the LG falls back to an input with a signal. Linux confirms the new input with F5. Do not assume the same mapping on another model.

`cargo test --locked` tests readback and Mac display selection without switching inputs. `cargo clippy --locked --all-targets -- -D warnings` checks the host build.
