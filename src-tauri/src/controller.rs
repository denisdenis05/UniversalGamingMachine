use gilrs::{Axis, Button, Gilrs};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{Emitter, Manager};

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Status {
    pub names: Vec<String>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
struct Frame {
    buttons: Vec<&'static str>,
    x: f32,
    y: f32,
}
pub fn start(app: tauri::AppHandle, focused: Arc<AtomicBool>, status: Arc<Mutex<Status>>) {
    std::thread::spawn(move || {
        let mut pads = match Gilrs::new() {
            Ok(g) => g,
            Err(e) => {
                let s = Status {
                    names: vec![],
                    error: Some(format!("Controller access unavailable: {e}")),
                };
                *status.lock().unwrap() = s.clone();
                let _ = app.emit("controller-status", s);
                return;
            }
        };
        let mut previous = Frame::default();
        let mut previous_status = Status::default();
        let mut armed = false;
        let mut was_focused = false;
        loop {
            if app.get_webview_window("main").is_none() {
                break;
            }
            let mut connection_changed = false;
            while let Some(event) = pads.next_event() {
                if matches!(
                    event.event,
                    gilrs::EventType::Connected | gilrs::EventType::Disconnected
                ) {
                    connection_changed = true;
                }
            }
            let virtual_mode = pads
                .gamepads()
                .any(|(_, g)| g.name() == "Gaming-Console-Gamepad");
            let s = Status {
                names: pads
                    .gamepads()
                    .filter(|(_, g)| !virtual_mode || g.name() == "Gaming-Console-Gamepad")
                    .map(|(_, g)| g.name().to_owned())
                    .collect(),
                error: None,
            };
            if s != previous_status {
                *status.lock().unwrap() = s.clone();
                let _ = app.emit("controller-status", &s);
                previous_status = s;
            }
            let mut frame = Frame::default();
            // One active pad per frame; never combine contradictory directions from two pads.
            for (_, pad) in pads.gamepads() {
                // Prefer the forwarded pad when evsieve is active, avoiding duplicate
                // devices and stale pre-grab physical state.
                if virtual_mode && pad.name() != "Gaming-Console-Gamepad" {
                    continue;
                }
                let mut candidate = Frame::default();
                for (button, action) in [
                    (Button::South, "confirm"),
                    (Button::East, "cancel"),
                    (Button::LeftTrigger, "previous"),
                    (Button::RightTrigger, "next"),
                    (Button::DPadLeft, "left"),
                    (Button::DPadRight, "right"),
                    (Button::DPadUp, "up"),
                    (Button::DPadDown, "down"),
                    (Button::Mode, "home"),
                    (Button::Start, "options"),
                ] {
                    if pad.is_pressed(button) {
                        candidate.buttons.push(action);
                    }
                }
                candidate.x = pad.value(Axis::LeftStickX);
                candidate.y = -pad.value(Axis::LeftStickY);
                if !candidate.buttons.is_empty()
                    || candidate.x.abs() > 0.25
                    || candidate.y.abs() > 0.25
                {
                    frame = candidate;
                    break;
                }
            }
            let active = focused.load(Ordering::Relaxed);
            if !active || !was_focused || connection_changed {
                armed = false;
            }
            if frame.buttons.is_empty() && frame.x.abs() < 0.25 && frame.y.abs() < 0.25 {
                armed = true;
            }
            was_focused = active;
            if !active || !armed {
                frame = Frame::default();
            }
            if frame != previous {
                let _ = app.emit("controller-frame", &frame);
                previous = frame;
            }
            pads.inc();
            std::thread::sleep(Duration::from_millis(16));
        }
    });
}
