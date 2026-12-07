//! Dev tool, not part of the app: prints every input report a HID device sends,
//! one line per report, for each of its collections.
//!
//!   cargo run --example hid_dump -- 046d:c09d
//!
//! With no argument (double-clicked) it lists the devices and asks for one.
//!
//! Then press the button you are investigating (the DPI button, say) and watch
//! which collection prints what. Ctrl+C to stop; `> dump.txt` to save it.
//! Windows owns the mouse/keyboard collections, so those report "Access is
//! denied"; vendor collections (HID++ and the like) still dump.

use std::time::Instant;

fn main() {
    let api = hidapi::HidApi::new().expect("hidapi init");
    let arg = std::env::args().nth(1).unwrap_or_else(|| pick_device(&api));
    let Some((vid, pid)) = arg.split_once(':').and_then(|(v, p)| {
        Some((u16::from_str_radix(v.trim(), 16).ok()?, u16::from_str_radix(p.trim(), 16).ok()?))
    }) else {
        eprintln!("not a vvvv:pppp id: {arg}   (hex vendor:product, e.g. 046d:c09d)");
        wait_for_enter();
        return;
    };
    let start = Instant::now();
    let mut readers = Vec::new();
    for info in api.device_list().filter(|d| d.vendor_id() == vid && d.product_id() == pid) {
        let tag = format!(
            "if{} {:04x}:{:04x}",
            info.interface_number(),
            info.usage_page(),
            info.usage()
        );
        let device = match info.open_device(&api) {
            Ok(device) => device,
            Err(error) => {
                println!("{tag}: open failed: {error}");
                continue;
            }
        };
        println!("{tag}: listening ({})", info.product_string().unwrap_or("no name"));
        readers.push(std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            loop {
                match device.read(&mut buf) {
                    Ok(0) => {}
                    Ok(n) => {
                        let hex: Vec<String> = buf[..n].iter().map(|b| format!("{b:02x}")).collect();
                        println!("[{:>8.3}s] {tag}: {}", start.elapsed().as_secs_f64(), hex.join(" "));
                    }
                    Err(error) => {
                        println!("{tag}: read failed, stopped: {error}");
                        return;
                    }
                }
            }
        }));
    }
    if readers.is_empty() {
        eprintln!("nothing to listen to on {arg}: is it plugged in?");
    }
    for reader in readers {
        let _ = reader.join();
    }
    // Double-clicked, the console would close before the last lines can be read.
    wait_for_enter();
}

/// No argument (the exe was double-clicked): list the devices and ask for one.
fn pick_device(api: &hidapi::HidApi) -> String {
    let mut seen = std::collections::BTreeMap::new();
    for d in api.device_list() {
        seen.entry((d.vendor_id(), d.product_id()))
            .or_insert_with(|| d.product_string().unwrap_or("").to_string());
    }
    for ((vid, pid), name) in &seen {
        println!("  {vid:04x}:{pid:04x}  {name}");
    }
    print!("\nwhich device (vvvv:pppp)? ");
    std::io::Write::flush(&mut std::io::stdout()).ok();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).ok();
    line.trim().to_string()
}

fn wait_for_enter() {
    println!("\npress Enter to close");
    std::io::stdin().read_line(&mut String::new()).ok();
}
