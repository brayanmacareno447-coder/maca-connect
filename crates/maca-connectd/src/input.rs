use std::{
    env,
    sync::mpsc::{self, Sender},
    thread,
};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, MOTION_NOTIFY_EVENT},
        xtest,
    },
    rust_connection::RustConnection,
};

#[derive(Debug, Clone)]
pub enum InputCommand {
    Move { dx: i16, dy: i16 },
    Click(u8),
    ButtonDown(u8),
    ButtonUp(u8),
    Scroll { dx: i32, dy: i32 },
}

#[derive(Clone)]
pub struct InputEngine {
    tx: Sender<InputCommand>,
}

pub fn map_button_code(name: &str) -> Option<u8> {
    match name {
        "left" => Some(1),
        "middle" => Some(2),
        "right" => Some(3),
        "scroll_up" => Some(4),
        "scroll_down" => Some(5),
        "scroll_left" => Some(6),
        "scroll_right" => Some(7),
        _ => None,
    }
}

impl InputEngine {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<InputCommand>();
        thread::spawn(move || {
            let mut conn: Option<RustConnection> = None;

            while let Ok(first) = rx.recv() {
                let mut pending_dx: i32 = 0;
                let mut pending_dy: i32 = 0;
                let mut actions: Vec<InputCommand> = Vec::new();

                let mut push_cmd = |cmd: InputCommand| match cmd {
                    InputCommand::Move { dx, dy } => {
                        pending_dx += dx as i32;
                        pending_dy += dy as i32;
                    }
                    other => actions.push(other),
                };

                push_cmd(first);
                while let Ok(next) = rx.try_recv() {
                    push_cmd(next);
                }

                if conn.is_none() {
                    let disp = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
                    if let Ok((c, _)) = RustConnection::connect(Some(&disp)) {
                        conn = Some(c);
                    }
                }

                let Some(c) = conn.as_ref() else {
                    continue;
                };

                let mut failed = false;
                if pending_dx != 0 || pending_dy != 0 {
                    let dx = pending_dx.clamp(-450, 450) as i16;
                    let dy = pending_dy.clamp(-450, 450) as i16;
                    if xtest::fake_input(
                        c,
                        MOTION_NOTIFY_EVENT,
                        1, // 1 = movimiento relativo en XTest
                        x11rb::CURRENT_TIME,
                        x11rb::NONE,
                        dx,
                        dy,
                        0,
                    )
                    .is_err()
                    {
                        failed = true;
                    }
                }

                for cmd in actions {
                    if failed {
                        break;
                    }
                    match cmd {
                        InputCommand::Click(btn) => {
                            if xtest::fake_input(c, BUTTON_PRESS_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                || xtest::fake_input(c, BUTTON_RELEASE_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                            {
                                failed = true;
                            }
                        }
                        InputCommand::ButtonDown(btn) => {
                            if xtest::fake_input(c, BUTTON_PRESS_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err() {
                                failed = true;
                            }
                        }
                        InputCommand::ButtonUp(btn) => {
                            if xtest::fake_input(c, BUTTON_RELEASE_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err() {
                                failed = true;
                            }
                        }
                        InputCommand::Scroll { dx, dy } => {
                            let v_btn = if dy > 0 { 5u8 } else { 4u8 };
                            for _ in 0..dy.abs().min(10) {
                                if xtest::fake_input(c, BUTTON_PRESS_EVENT, v_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                    || xtest::fake_input(c, BUTTON_RELEASE_EVENT, v_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                {
                                    failed = true;
                                    break;
                                }
                            }
                            if !failed {
                                let h_btn = if dx > 0 { 7u8 } else { 6u8 };
                                for _ in 0..dx.abs().min(10) {
                                    if xtest::fake_input(c, BUTTON_PRESS_EVENT, h_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                        || xtest::fake_input(c, BUTTON_RELEASE_EVENT, h_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                    {
                                        failed = true;
                                        break;
                                    }
                                }
                            }
                        }
                        InputCommand::Move { .. } => {}
                    }
                }

                if !failed && c.flush().is_err() {
                    failed = true;
                }
                if failed {
                    conn = None;
                }
            }
        });
        Self { tx }
    }

    pub fn move_rel(&self, dx: i32, dy: i32) {
        let cdx = dx.clamp(-400, 400) as i16;
        let cdy = dy.clamp(-400, 400) as i16;
        if cdx != 0 || cdy != 0 {
            let _ = self.tx.send(InputCommand::Move { dx: cdx, dy: cdy });
        }
    }

    pub fn click(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            let _ = self.tx.send(InputCommand::Click(code));
        }
    }

    pub fn button_down(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            let _ = self.tx.send(InputCommand::ButtonDown(code));
        }
    }

    pub fn button_up(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            let _ = self.tx.send(InputCommand::ButtonUp(code));
        }
    }

    pub fn scroll(&self, dx: i32, dy: i32) {
        if dx != 0 || dy != 0 {
            let _ = self.tx.send(InputCommand::Scroll { dx, dy });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_mouse_buttons() {
        assert_eq!(map_button_code("left"), Some(1));
        assert_eq!(map_button_code("right"), Some(3));
        assert_eq!(map_button_code("scroll_up"), Some(4));
        assert_eq!(map_button_code("unknown"), None);
    }
}
