use super::{Input, logitech, notify, switch_monitor};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::{env, fs, thread, time::Duration};

#[cfg(target_os = "linux")]
const HERE: Input = Input::Linux;
#[cfg(target_os = "linux")]
const PEER: Input = Input::Mac;
#[cfg(target_os = "macos")]
const HERE: Input = Input::Mac;
#[cfg(target_os = "macos")]
const PEER: Input = Input::Linux;

struct Config {
    listen: String,
    peer: String,
    secret: String,
}

fn parse(text: &str) -> Option<Config> {
    let get = |key: &str| {
        text.lines().find_map(|line| {
            let (k, v) = line.split_once('=')?;
            (k.trim() == key).then(|| v.trim().to_owned())
        })
    };
    let config = Config {
        listen: get("listen")?,
        peer: get("peer")?,
        secret: get("secret")?,
    };
    (config.secret.len() >= 32 && !config.secret.contains(char::is_whitespace)).then_some(config)
}

fn authorized(line: &str, secret: &str) -> bool {
    let expected = format!("{secret} come");
    let got = line.trim_end_matches(['\r', '\n']);
    got.len() == expected.len()
        && got
            .bytes()
            .zip(expected.bytes())
            .fold(0, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// Records that the IQUNIX arrived here and returns whether the other computer must hand over.
fn arrive(location: &Mutex<Option<Input>>) -> bool {
    location
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .replace(HERE)
        != Some(HERE)
}

fn monitor_failed(location: &Mutex<Option<Input>>) {
    let mut location = location.lock().unwrap_or_else(|e| e.into_inner());
    if *location == Some(HERE) {
        *location = None;
    }
}

fn request(config: &Config) -> Result<(), String> {
    let address = config
        .peer
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("Peer has no address")?;
    let mut stream =
        TcpStream::connect_timeout(&address, Duration::from_secs(3)).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .map_err(|e| e.to_string())?;
    writeln!(stream, "{} come", config.secret).map_err(|e| e.to_string())?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(|e| e.to_string())?;
    if reply.trim() == "ok" {
        Ok(())
    } else {
        Err(format!("Peer replied {reply:?}"))
    }
}

#[cfg(target_os = "linux")]
fn recover_after_resume(resumed: bool, read: impl FnOnce() -> Result<Input, String>) -> bool {
    resumed && read() == Ok(PEER)
}

fn arrived(location: &Mutex<Option<Input>>, config: &Config, resumed: bool) {
    if !arrive(location) {
        #[cfg(target_os = "macos")]
        return;
        #[cfg(target_os = "linux")]
        if !recover_after_resume(resumed, super::current) {
            return;
        }
        #[cfg(target_os = "linux")]
        eprintln!("IQUNIX: recovering a missed display handoff after resume");
    }
    let _ = resumed;
    let monitor = thread::spawn(|| switch_monitor(HERE));
    if let Err(error) = request(config) {
        notify(&format!(
            "IQUNIX arrived, but the other computer didn't send the mouse: {error}"
        ));
    }
    if let Ok(Err(error)) = monitor.join() {
        monitor_failed(location);
        notify(&format!(
            "IQUNIX arrived, but the monitor didn't switch: {error}"
        ));
    }
}

fn serve(listener: TcpListener, config: &Config, location: &Mutex<Option<Input>>) {
    for stream in listener.incoming().flatten() {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut line = String::new();
        if BufReader::new((&stream).take(256))
            .read_line(&mut line)
            .is_err()
            || !authorized(&line, &config.secret)
        {
            continue;
        }
        *location.lock().unwrap_or_else(|e| e.into_inner()) = Some(PEER);
        let result = logitech::mouse(PEER);
        if let Err(error) = &result {
            notify(&format!("IQUNIX handoff failed: {error}"));
        }
        let _ = writeln!(&stream, "{}", if result.is_ok() { "ok" } else { "error" });
    }
}

#[cfg(target_os = "linux")]
fn open_interface(name: &str, descriptor_prefix: &[u8], write: bool) -> Result<fs::File, String> {
    let path = fs::canonicalize(format!("/dev/input/by-id/{name}"))
        .map_err(|e| format!("IQUNIX receiver: {e}"))?;
    let device = std::path::Path::new("/sys/class/hidraw")
        .join(path.file_name().ok_or("Invalid hidraw path")?)
        .join("device");
    let identity = fs::read_to_string(device.join("uevent")).map_err(|e| e.to_string())?;
    let descriptor = fs::read(device.join("report_descriptor")).map_err(|e| e.to_string())?;
    if !identity
        .lines()
        .any(|s| s == "HID_ID=0003:0000320F:00005088")
        || !descriptor.starts_with(descriptor_prefix)
    {
        return Err(format!("Unexpected IQUNIX interface {name}"));
    }
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .read(true)
        .write(write)
        .custom_flags(if write {
            rustix::fs::OFlags::NONBLOCK.bits() as i32
        } else {
            0
        })
        .open(path)
        .map_err(|e| e.to_string())
}

/// Whether the MG75 is currently linked to the 2.4 GHz receiver, by asking it for its VIA version.
#[cfg(target_os = "linux")]
fn present() -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let Ok(mut receiver) = open_interface(
        "usb-Telink_IQUNIX_2.4GHz-if01-hidraw",
        &[0x06, 0x60, 0xff, 0x09, 0x61],
        true,
    ) else {
        return false;
    };
    let mut get_version = [0u8; 33];
    get_version[1] = 1;
    let timeout = Timespec {
        tv_sec: 0,
        tv_nsec: 350_000_000,
    };
    for _ in 0..4 {
        if receiver.write_all(&get_version).is_err() {
            return false;
        }
        let mut fds = [PollFd::new(&receiver, PollFlags::IN)];
        if poll(&mut fds, Some(&timeout)).unwrap_or(0) == 0 {
            continue;
        }
        let mut reply = [0u8; 32];
        if receiver.read(&mut reply).unwrap_or(0) == 32 && reply.starts_with(&[1, 0, 11]) {
            return true;
        }
    }
    false
}

#[cfg(target_os = "linux")]
fn suspended_seconds() -> i64 {
    use rustix::time::{ClockId, clock_gettime};
    clock_gettime(ClockId::Boottime).tv_sec - clock_gettime(ClockId::Monotonic).tv_sec
}

/// Calls `on_arrival` when the MG75 links to the receiver. Joining and leaving both send an
/// all-zero report without a key press before it; only a live VIA reply tells them apart.
#[cfg(target_os = "linux")]
fn watch(on_arrival: impl Fn(bool)) {
    let mut last_suspend = suspended_seconds();
    loop {
        let keyboard = open_interface(
            "usb-Telink_IQUNIX_2.4GHz-hidraw",
            &[0x05, 0x01, 0x09, 0x06],
            false,
        );
        match keyboard {
            Ok(mut keyboard) => {
                let mut released = true;
                let mut report = [0u8; 64];
                while let Ok(n) = keyboard.read(&mut report) {
                    let zero = report[..n].iter().all(|&b| b == 0);
                    if zero && released {
                        thread::sleep(Duration::from_millis(100));
                        let linked = present();
                        eprintln!("IQUNIX release burst; linked to receiver: {linked}");
                        if linked {
                            let suspended = suspended_seconds();
                            let resumed = suspended - last_suspend > 1;
                            last_suspend = suspended;
                            on_arrival(resumed);
                        }
                    }
                    released = zero;
                }
            }
            Err(error) => eprintln!("IQUNIX: {error}"),
        }
        thread::sleep(Duration::from_secs(5));
    }
}

#[cfg(target_os = "macos")]
fn present() -> bool {
    use core_foundation::{
        base::TCFType,
        dictionary::{CFDictionary, CFDictionaryRef},
        string::CFString,
    };
    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOServiceGetMatchingService(port: u32, matching: CFDictionaryRef) -> u32;
        fn IOObjectRelease(object: u32) -> i32;
    }
    let properties = CFDictionary::from_CFType_pairs(&[(
        CFString::new("Product"),
        CFString::new("IQUNIX MG75 BT1"),
    )]);
    let matching = CFDictionary::from_CFType_pairs(&[
        (
            CFString::new("IOProviderClass"),
            CFString::new("IOHIDUserDevice").into_CFType(),
        ),
        (CFString::new("IOPropertyMatch"), properties.into_CFType()),
    ]);
    let service = unsafe { IOServiceGetMatchingService(0, matching.as_concrete_TypeRef()) };
    std::mem::forget(matching);
    if service == 0 {
        return false;
    }
    unsafe { IOObjectRelease(service) };
    true
}

#[cfg(target_os = "macos")]
fn watch(on_arrival: impl Fn(bool)) {
    let mut was = present();
    loop {
        thread::sleep(Duration::from_millis(150));
        let now = present();
        if now && !was {
            on_arrival(false);
        }
        was = now;
    }
}

/// Follows the IQUNIX when `~/.config/portflip/peer` exists: the computer it arrives at switches
/// the monitor and asks the other Portflip to send over the MX Master 4.
pub fn start() {
    let Some(text) = env::home_dir()
        .and_then(|home| fs::read_to_string(home.join(".config/portflip/peer")).ok())
    else {
        return;
    };
    let Some(config) = parse(&text) else {
        eprintln!(
            "IQUNIX: ~/.config/portflip/peer needs listen, peer and a secret of 32+ characters"
        );
        return;
    };
    let listener = match TcpListener::bind(&config.listen) {
        Ok(listener) => listener,
        Err(error) => return eprintln!("IQUNIX: cannot listen on {}: {error}", config.listen),
    };
    let config = Arc::new(config);
    let location = Arc::new(Mutex::new(present().then_some(HERE)));
    let (server_config, server_location) = (config.clone(), location.clone());
    thread::spawn(move || serve(listener, &server_config, &server_location));
    thread::spawn(move || watch(|resumed| arrived(&location, &config, resumed)));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn reads_config_and_rejects_weak_secrets() {
        let config = parse(&format!(
            "listen = 100.1.2.3:47815\npeer = mac:47815\nsecret = {SECRET}\n"
        ))
        .unwrap();
        assert_eq!(
            (config.listen.as_str(), config.peer.as_str()),
            ("100.1.2.3:47815", "mac:47815")
        );
        assert!(parse("listen = a:1\npeer = b:1\nsecret = short").is_none());
        assert!(parse(&format!("peer = b:1\nsecret = {SECRET}")).is_none());
    }

    #[test]
    fn only_the_exact_secret_is_accepted() {
        assert!(authorized(&format!("{SECRET} come\n"), SECRET));
        assert!(!authorized(&format!("{SECRET} comes\n"), SECRET));
        assert!(!authorized("x come\n", SECRET));
        assert!(!authorized("", SECRET));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn resume_only_recovers_when_the_display_is_still_on_the_peer() {
        assert!(!recover_after_resume(false, || panic!("unexpected query")));
        assert!(!recover_after_resume(true, || Ok(HERE)));
        assert!(!recover_after_resume(true, || Err("unavailable".into())));
        assert!(recover_after_resume(true, || Ok(PEER)));
    }

    #[test]
    fn failed_monitor_switch_allows_another_arrival_without_forgetting_the_peer() {
        let location = Mutex::new(None);
        assert!(arrive(&location));
        monitor_failed(&location);
        assert!(arrive(&location));

        *location.lock().unwrap() = Some(PEER);
        monitor_failed(&location);
        assert_eq!(*location.lock().unwrap(), Some(PEER));
    }

    #[test]
    fn waking_where_it_already_was_does_not_switch() {
        let location = Mutex::new(Some(HERE));
        assert!(!arrive(&location));
        *location.lock().unwrap() = Some(PEER);
        assert!(arrive(&location));
        assert!(!arrive(&location));
        assert!(arrive(&Mutex::new(None)));
    }
}
