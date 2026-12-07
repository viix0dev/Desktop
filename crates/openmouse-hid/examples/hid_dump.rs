//! Dev tool, not part of the app: prints every input report a HID device sends,
//! one line per report, for each of its collections.
//!
//!   cargo run --example hid_dump -- 046d:c09d
//!
//! Then press the button you are investigating (the DPI button, say) and watch
//! which collection prints what. Ctrl+C to stop; `> dump.txt` to save it.
//! Windows owns the mouse/keyboard collections, so those report "Access is
//! denied"; vendor collections (HID++ and the like) still dump.

use std::time::Instant;

fn main() {
    let usage = "usage: hid_dump vvvv:pppp   (hex vendor:product, e.g. 046d:c09d)";
    let arg = std::env::args().nth(1).expect(usage);
    let (vid, pid) = arg.split_once(':').expect(usage);
    let vid = u16::from_str_radix(vid, 16).expect(usage);
    let pid = u16::from_str_radix(pid, 16).expect(usage);

    let api = hidapi::HidApi::new().expect("hidapi init");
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
}
