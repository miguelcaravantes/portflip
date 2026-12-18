mod iqunix;
mod logitech;

use rune::{App, AppSpec, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};
use std::{env, process::Command, sync::mpsc};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
    Linux = 208,
    Mac = 209,
    Switch = 145,
    Hdmi1 = 144,
}

fn run(command: &mut Command) -> Result<String, String> {
    let output = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        return Err(format!(
            "{command:?}: {} {stdout}{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(stdout.trim().to_owned())
}

#[cfg(target_os = "linux")]
fn ddc() -> Command {
    let mut cmd = Command::new("ddcutil");
    cmd.args(["--mfg", "GSM", "--model", "LG ULTRAGEAR+"]);
    cmd
}

#[cfg(target_os = "linux")]
fn parse_status(status: &str) -> Result<Input, String> {
    match status.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["VCP", "F5", "CNC", _, _, "x00", "x01"] => Ok(Input::Linux),
        ["VCP", "F5", "CNC", _, _, "x00", "x02"] => Ok(Input::Mac),
        _ => Err(format!("Unknown LG input: {status}")),
    }
}

#[cfg(target_os = "linux")]
fn current() -> Result<Input, String> {
    parse_status(&run(ddc().args(["getvcp", "f5", "--terse"]))?)
}

#[cfg(target_os = "linux")]
fn switch_monitor(input: Input) -> Result<(), String> {
    run(ddc().args([
        "--i2c-source-addr=0x50",
        "--noverify",
        "setvcp",
        "f4",
        &(input as u8).to_string(),
    ]))?;
    if matches!(input, Input::Switch | Input::Hdmi1) {
        return Ok(());
    }
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if current() == Ok(input) {
            return Ok(());
        }
    }
    Err(format!("LG did not confirm {input:?}"))
}

#[cfg(any(target_os = "macos", test))]
fn mac_serial(list: &str) -> Result<&str, String> {
    let mut matches = list.lines().filter_map(|line| {
        line.split_once("] LG ULTRAGEAR+ (")
            .and_then(|(_, rest)| rest.split_once(')'))
            .map(|(serial, _)| serial)
    });
    match (matches.next(), matches.next()) {
        (Some(serial), None)
            if !serial.is_empty() && serial.bytes().all(|b| b.is_ascii_alphanumeric()) =>
        {
            Ok(serial)
        }
        _ => Err("Expected one LG ULTRAGEAR+ with a serial in m1ddc display list all".into()),
    }
}

#[cfg(target_os = "macos")]
fn switch_monitor(input: Input) -> Result<(), String> {
    let tool = env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("m1ddc");
    let list = run(Command::new(&tool).args(["display", "list", "all"]))?;
    let serial = mac_serial(&list)?;
    run(Command::new(tool).args([
        "display",
        &format!("serial={serial}"),
        "set",
        "input-alt",
        &(input as u8).to_string(),
    ]))?;
    Ok(())
}

fn switch(input: Input) -> Result<(), String> {
    let result = switch_monitor(input).and_then(|()| {
        logitech::follow(input)
            .map_err(|e| format!("Monitor command sent, but Logitech switching failed: {e}"))
    });
    if let Err(error) = &result {
        notify(error);
    }
    result
}

fn notify(message: &str) {
    eprintln!("{message}");
    #[cfg(target_os = "linux")]
    let _ = Command::new("notify-send")
        .args(["Portflip", message])
        .status();
    #[cfg(target_os = "macos")]
    let _ = Command::new("osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "display notification (item 1 of argv) with title \"Portflip\"",
            "-e",
            "end run",
            message,
        ])
        .status();
}

fn icon() -> TrayIcon {
    let mut pixels = vec![0; 44 * 44 * 4];
    for y in 0..44 {
        for x in 0..44 {
            let screen = (2..42).contains(&x)
                && (5..33).contains(&y)
                && !((6..38).contains(&x) && (9..29).contains(&y));
            if screen
                || ((20..24).contains(&x) && (33..37).contains(&y))
                || ((12..32).contains(&x) && (37..41).contains(&y))
            {
                let i = (y * 44 + x) * 4;
                pixels[i..i + 4].fill(255);
            }
        }
    }
    TrayIcon::rgba(44, 44, pixels).template(true)
}

fn worker() -> mpsc::Sender<Input> {
    let (send, receive) = mpsc::channel::<Input>();
    std::thread::spawn(move || {
        for input in receive {
            if let Err(e) = switch(input) {
                eprintln!("{e}");
            }
        }
    });
    send
}

fn tray() -> Result<(), String> {
    let app = App::new(AppSpec::new("Portflip", (240., 100.), worker, |_, _| {
        rune::el()
    }))
    .keep_running()
    .windowless()
    .accessory();
    #[cfg(target_os = "macos")]
    let app = app.global_shortcut("ctrl+alt+semicolon", |send, _| {
        let _ = send.send(Input::Linux);
    });
    let handle = app.handle();
    let spec = TraySpec::new("dev.portflip.app", "Portflip", icon())
        .tooltip("Portflip · Click to switch computers · Right-click for inputs")
        .menu(vec![
            TrayItem::action("mac", "Mac · USB-C"),
            TrayItem::action("linux", "Linux · DisplayPort"),
            TrayItem::action("switch", "Nintendo Switch 2 · HDMI 2"),
            TrayItem::action("hdmi1", "TV box · HDMI 1"),
            TrayItem::Separator,
            TrayItem::action("quit", "Quit Portflip"),
        ]);
    let tray = Tray::new(spec, move |event| {
        if let TrayEvent::Activate { .. } = event {
            handle.update(|send, _| {
                let _ = send.send(if cfg!(target_os = "macos") {
                    Input::Linux
                } else {
                    Input::Mac
                });
            });
        } else if let TrayEvent::Menu(id) = event {
            match id.as_str() {
                "linux" => handle.update(|send, _| {
                    let _ = send.send(Input::Linux);
                }),
                "mac" => handle.update(|send, _| {
                    let _ = send.send(Input::Mac);
                }),
                "switch" => handle.update(|send, _| {
                    let _ = send.send(Input::Switch);
                }),
                "hdmi1" => handle.update(|send, _| {
                    let _ = send.send(Input::Hdmi1);
                }),
                "quit" => handle.quit(),
                _ => (),
            }
        }
    })
    .map_err(|e| e.to_string())?;
    iqunix::start();
    app.run();
    drop(tray);
    Ok(())
}

fn main() -> Result<(), String> {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => tray(),
        [arg] if arg == "linux" => switch(Input::Linux),
        [arg] if arg == "mac" => switch(Input::Mac),
        [arg] if arg == "switch" => switch(Input::Switch),
        [arg] if arg == "hdmi1" => switch(Input::Hdmi1),
        #[cfg(target_os = "linux")]
        [arg] if arg == "status" => {
            println!("{:?}", current()?);
            Ok(())
        }
        #[cfg(target_os = "linux")]
        [arg] if arg == "toggle" => switch(match current()? {
            Input::Linux => Input::Mac,
            Input::Mac | Input::Switch | Input::Hdmi1 => Input::Linux,
        }),
        _ => Err(
            "Usage: portflip [linux|mac|switch|hdmi1] (Linux also supports status and toggle)"
                .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_one_lg_even_when_inactive() {
        let lg = "[2] LG ULTRAGEAR+ (ABC123) no matching macOS display";
        assert_eq!(mac_serial(&format!("[1] Other (XYZ)\n{lg}")), Ok("ABC123"));
        assert!(mac_serial(&format!("{lg}\n{lg}")).is_err());
        assert!(mac_serial("[1] Other (XYZ)").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_shown_input_not_standard_input() {
        assert_eq!(parse_status("VCP F5 CNC x00 xff x00 x01"), Ok(Input::Linux));
        assert_eq!(parse_status("VCP F5 CNC x00 xff x00 x02"), Ok(Input::Mac));
        assert!(parse_status("VCP 60 SNC x0f").is_err());
        assert!(parse_status("VCP F5 CNC x00 xff x00 x03").is_err());
    }
}
