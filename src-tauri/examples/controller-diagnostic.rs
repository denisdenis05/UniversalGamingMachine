//! Read-only gilrs diagnostic. Does not grab devices or launch applications.
use gilrs::{Axis, Button, Gilrs};
use std::time::{Duration, Instant};
fn main() {
    let mut pads = Gilrs::new().expect("Controller access");
    let start = Instant::now();
    let mut shown = false;
    while start.elapsed() < Duration::from_secs(12) {
        while let Some(e) = pads.next_event() { println!("{e:?}"); }
        if !shown {
            for (id,p) in pads.gamepads() {
                println!("Pad {id}: {} UUID={} left=({}, {}) shoulders=({}, {}) south={}", p.name(),p.uuid().iter().map(|b|format!("{b:02x}")).collect::<String>(),p.value(Axis::LeftStickX),p.value(Axis::LeftStickY),p.is_pressed(Button::LeftTrigger),p.is_pressed(Button::RightTrigger),p.is_pressed(Button::South));
            }
            shown=true;
        }
        pads.inc();
        std::thread::sleep(Duration::from_millis(16));
    }
}
