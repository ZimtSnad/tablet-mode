use evdev::*;
use std::process::Command;

enum Mode {
    Tablet,
    Laptop,
}

fn noctalia_config_set(arg1: &str, arg2: &str) {
    let _ = Command::new("noctalia")
        .args(["msg", "config-set", arg1, arg2])
        .output();
}

fn apply_mode(mode: Mode) {
    match mode {
        Mode::Laptop => {
            noctalia_config_set("bar.default.smart_auto_hide", "true");
            noctalia_config_set("bar.default.reserve_space", "false");
            // println!("Switched to laptop!");
        }
        Mode::Tablet => {
            noctalia_config_set("bar.default.smart_auto_hide", "false");
            noctalia_config_set("bar.default.reserve_space", "true");
            // println!("Switched to Tablet!");
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut device = Device::open("/dev/input/tablet-mode-switch")?;
    let switches = device.get_switch_state()?;
    if switches.contains(SwitchCode::SW_TABLET_MODE) {
        apply_mode(Mode::Tablet);
    } else {
        apply_mode(Mode::Laptop);
    }
    loop {
        for event in device.fetch_events()? {
            match event.destructure() {
                EventSummary::Switch(_, SwitchCode::SW_TABLET_MODE, value) => {
                    // value == 1 => Tablet, value == 0 => Laptop
                    if value == 1 {
                        apply_mode(Mode::Tablet);
                    } else {
                        apply_mode(Mode::Laptop);
                    }
                    // println!("Switch changed! Value:{value}");
                }
                _ => {}
            }
        }
    }
}
