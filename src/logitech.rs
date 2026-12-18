use super::{Input, run};
use std::{env, process::Command};

#[cfg(target_os = "macos")]
const OPENLOGI: &str = "/opt/homebrew/bin/openlogi";
#[cfg(target_os = "linux")]
const OPENLOGI: &str = "openlogi";

fn host(input: Input) -> &'static str {
    match input {
        Input::Mac => "0",
        Input::Linux => "1",
        Input::Switch | Input::Hdmi1 => unreachable!("Logitech devices only follow the computers"),
    }
}

fn online_devices(json: &str) -> Result<Vec<&'static str>, String> {
    let inventory: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let devices = inventory["data"]["devices"]
        .as_array()
        .ok_or("Missing OpenLogi inventory")?;
    Ok([
        "MX Master 4",
        "MX Mechanical Mini",
        "MX Mechanical Mini for Mac",
    ]
    .into_iter()
    .filter(|name| {
        devices
            .iter()
            .any(|d| d["online"] == true && d["name"] == *name)
    })
    .collect())
}

pub fn follow(input: Input) -> Result<(), String> {
    send_to(input, false)
}

/// Sends the MX Master 4 to `input`, first waiting up to 10 s for it to come online here,
/// since it may still be arriving from the other computer.
pub fn mouse(input: Input) -> Result<(), String> {
    if !enabled(input) {
        return Ok(());
    }
    for _ in 0..10 {
        let inventory = run(Command::new(OPENLOGI).args(["api", "devices"]))?;
        if online_devices(&inventory)?.contains(&"MX Master 4") {
            return send_to(input, true);
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    Err("MX Master 4 is not connected to this computer".into())
}

fn enabled(input: Input) -> bool {
    let local = if cfg!(target_os = "macos") {
        Input::Mac
    } else {
        Input::Linux
    };
    input != local
        && !matches!(input, Input::Switch | Input::Hdmi1)
        && env::home_dir().is_some_and(|home| home.join(".config/portflip/logitech").is_file())
}

fn send_to(input: Input, mouse_only: bool) -> Result<(), String> {
    if !enabled(input) {
        return Ok(());
    }
    let inventory = run(Command::new(OPENLOGI).args(["api", "devices"]))?;
    switch_online(&inventory, mouse_only, |device| {
        run(Command::new(OPENLOGI).args([
            "diag",
            "host-switch",
            "--device",
            device,
            "--host",
            host(input),
        ]))
    })
}

fn switch_online(
    inventory: &str,
    mouse_only: bool,
    mut send: impl FnMut(&'static str) -> Result<String, String>,
) -> Result<(), String> {
    let mut failures = Vec::new();
    for device in online_devices(inventory)? {
        if mouse_only && device != "MX Master 4" {
            continue;
        }
        if let Err(error) = send(device) {
            eprintln!("{error}");
            failures.push(device);
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_zero_based_easy_switch_channels() {
        assert_eq!(host(Input::Mac), "0");
        assert_eq!(host(Input::Linux), "1");
    }

    #[test]
    fn missing_or_offline_devices_are_skipped_without_error() {
        let mouse = serde_json::json!({"name": "MX Master 4", "online": true});
        let keyboard = serde_json::json!({"name": "MX Mechanical Mini for Mac", "online": true});
        for (devices, expected) in [
            (serde_json::json!([mouse]), vec!["MX Master 4"]),
            (
                serde_json::json!([keyboard]),
                vec!["MX Mechanical Mini for Mac"],
            ),
            (
                serde_json::json!([mouse, {"name": keyboard["name"], "online": false}]),
                vec!["MX Master 4"],
            ),
            (
                serde_json::json!([keyboard, {"name": mouse["name"], "online": false}]),
                vec!["MX Mechanical Mini for Mac"],
            ),
            (serde_json::json!([]), vec![]),
        ] {
            let inventory = serde_json::json!({"data": {"devices": devices}});
            let mut sent = Vec::new();
            switch_online(&inventory.to_string(), false, |device| {
                sent.push(device);
                Ok(String::new())
            })
            .unwrap();
            assert_eq!(sent, expected);
        }
    }

    #[test]
    fn disconnect_during_switch_does_not_cancel_the_other_device() {
        let inventory = r#"{"data":{"devices":[
            {"name":"MX Mechanical Mini for Mac","online":true},
            {"name":"MX Master 4","online":true}
        ]}}"#;
        let targets = ["MX Master 4", "MX Mechanical Mini for Mac"];
        for disconnected in targets {
            let mut sent = Vec::new();
            let result = switch_online(inventory, false, |device| {
                sent.push(device);
                if device == disconnected {
                    Err("disconnected".into())
                } else {
                    Ok(String::new())
                }
            });
            assert_eq!(sent, targets);
            assert_eq!(result, Err(disconnected.to_owned()));
        }
    }

    #[test]
    fn switches_only_online_targets_mouse_first() {
        let inventory = r#"{"data":{"devices":[
            {"name":"MX Mechanical Mini for Mac","online":true},
            {"name":"MX Master 3S","online":true},
            {"name":"MX Mechanical Mini","online":false},
            {"name":"MX Master 4","online":true},
            {"name":"IQUNIX","online":true}
        ]}}"#;
        assert_eq!(
            online_devices(inventory).unwrap(),
            ["MX Master 4", "MX Mechanical Mini for Mac"]
        );
        let mut sent = Vec::new();
        switch_online(inventory, true, |device| {
            sent.push(device);
            Ok(String::new())
        })
        .unwrap();
        assert_eq!(sent, ["MX Master 4"]);
        assert!(online_devices("{}").is_err());
    }
}
