#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod api;
#[cfg(target_os = "macos")]
mod app;
mod discovery;
#[cfg(target_os = "macos")]
mod hid;
#[cfg(target_os = "macos")]
mod macos_keys;
mod profiles;
mod protocol;
mod shortcuts;

#[cfg(target_os = "macos")]
fn scan() -> Result<serde_json::Value, String> {
    use discovery::{select, BLUETOOTH};
    use protocol::Link;
    use serde_json::json;
    let devices = hid::scan()?;
    let mut links = Vec::new();
    let mut notes = Vec::new();
    for link in [Link::Usb, Link::Receiver] {
        match select(&devices, link) {
            Ok(i) => links.push(json!({"link":link,"location":devices[i].location})),
            Err(e) if e.starts_with("Multiple") => notes.push(e),
            _ => (),
        }
    }
    if devices.iter().any(|d| d.product == BLUETOOTH) {
        notes.push(
            "Bluetooth lighting is unavailable. Use a USB data cable or the 2.4 GHz receiver."
                .into(),
        );
    }
    if links.is_empty() && notes.is_empty() {
        notes.push(
            if devices.is_empty() {
                "Connect the keyboard by USB or 2.4 GHz, then rescan."
            } else {
                "No lighting interface found. Check Input Monitoring and rescan."
            }
            .into(),
        );
    }
    Ok(json!({"links":links, "notes":notes, "collections":devices}))
}

#[cfg(target_os = "macos")]
fn cli(args: &[String]) -> Result<(), String> {
    use protocol::Link;
    match args {
        [op] if op == "--diagnose" => {
            println!("{}", serde_json::to_string_pretty(&scan()?).unwrap())
        }
        [op] if op == "--profiles" => {
            for name in profiles::load()?.keys() {
                println!("{name}");
            }
        }
        [op, name, connection] if op == "--apply" => {
            let link = match connection.as_str() {
                "usb" => Link::Usb,
                "receiver" => Link::Receiver,
                _ => return Err("Use usb or receiver.".into()),
            };
            let scene = profiles::load()?.remove(name).ok_or("Profile not found.")?;
            let devices = hid::scan()?;
            let i = discovery::select(&devices, link)?;
            if hid::apply(link, devices[i].location, &scene)? {
                println!("Keyboard acknowledged the profile.");
            } else {
                return Err("Sent, but the firmware did not confirm every command.".into());
            }
        }
        [op] if op == "--help" || op == "-h" => println!(
            "WhiteWidow\n  --diagnose\n  --profiles\n  --apply 'Profile name' usb|receiver"
        ),
        _ => return Err("Unknown arguments. Run whitewidow --help.".into()),
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn main() {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|s| !s.starts_with("-psn_"))
        .collect();
    if args.is_empty() || args == ["--smoke-test"] {
        app::run(!args.is_empty());
    } else if let Err(e) = cli(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("WhiteWidow requires macOS 13 or later. Run cargo test to check the protocol on this platform.");
    std::process::exit(1);
}
