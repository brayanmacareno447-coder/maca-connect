use std::{
    env,
    process::{Command, Stdio},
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
    MoveAbsNorm { nx: u16, ny: u16 },
    ClickAbsNorm { btn: u8, nx: u16, ny: u16 },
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

pub fn norm_to_pixel(norm: u16, max_px: u16) -> i16 {
    if max_px <= 1 {
        return 0;
    }
    let val = ((norm as u64) * ((max_px - 1) as u64) + 32767) / 65535;
    val.min((max_px - 1) as u64) as i16
}

pub fn map_key_name(name: &str) -> Option<&'static str> {
    match name {
        "escape" => Some("Escape"),
        "tab" => Some("Tab"),
        "enter" => Some("Return"),
        "backspace" => Some("BackSpace"),
        "delete" => Some("Delete"),
        "space" => Some("space"),
        "up" => Some("Up"),
        "down" => Some("Down"),
        "left" => Some("Left"),
        "right" => Some("Right"),
        "page_up" => Some("Prior"),
        "page_down" => Some("Next"),
        "home" => Some("Home"),
        "end" => Some("End"),
        "f5" => Some("F5"),
        "f11" => Some("F11"),
        "super" => Some("Super_L"),
        "copy" => Some("ctrl+c"),
        "paste" => Some("ctrl+v"),
        "cut" => Some("ctrl+x"),
        "undo" => Some("ctrl+z"),
        "redo" => Some("ctrl+y"),
        "select_all" => Some("ctrl+a"),
        "close" => Some("alt+F4"),
        "alt_tab" => Some("alt+Tab"),
        _ => None,
    }
}

fn x11_cmd(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    if env::var("DISPLAY").is_err() {
        cmd.env("DISPLAY", ":0");
    }
    cmd
}

pub fn query_screen_size() -> (u16, u16) {
    let disp = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
    if let Ok((conn, screen_num)) = RustConnection::connect(Some(&disp)) {
        if let Some(screen) = conn.setup().roots.get(screen_num) {
            return (screen.width_in_pixels, screen.height_in_pixels);
        }
    }
    (1920, 1080)
}

pub fn type_text(text: &str) -> bool {
    let cleaned: String = text.chars().filter(|&c| c != '\0').take(2000).collect();
    if cleaned.is_empty() {
        return false;
    }
    x11_cmd("xdotool")
        .args(["type", "--clearmodifiers", "--delay", "2", "--", &cleaned])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn press_key(key: &str) -> bool {
    let Some(mapped) = map_key_name(key) else {
        return false;
    };
    x11_cmd("xdotool")
        .args(["key", "--clearmodifiers", mapped])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn run_gesture(gesture: &str) -> bool {
    match gesture {
        "three_left" => x11_cmd("i3-msg")
            .args(["workspace", "next"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "three_right" => x11_cmd("i3-msg")
            .args(["workspace", "prev"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "three_up" => x11_cmd("i3-msg")
            .args(["fullscreen", "toggle"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false),
        "three_down" => press_key("alt_tab"),
        _ => false,
    }
}

impl InputEngine {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<InputCommand>();
        thread::spawn(move || {
            let mut conn: Option<(RustConnection, u32, u16, u16)> = None;

            while let Ok(first) = rx.recv() {
                let mut pending_dx: i32 = 0;
                let mut pending_dy: i32 = 0;
                let mut pending_abs: Option<(u16, u16)> = None;
                let mut actions: Vec<InputCommand> = Vec::new();

                let mut push_cmd = |cmd: InputCommand| match cmd {
                    InputCommand::Move { dx, dy } => {
                        pending_dx += dx as i32;
                        pending_dy += dy as i32;
                    }
                    InputCommand::MoveAbsNorm { nx, ny } => {
                        pending_abs = Some((nx, ny));
                    }
                    other => actions.push(other),
                };

                push_cmd(first);
                while let Ok(next) = rx.try_recv() {
                    push_cmd(next);
                }

                if conn.is_none() {
                    let disp = env::var("DISPLAY").unwrap_or_else(|_| ":0".to_string());
                    if let Ok((c, screen_num)) = RustConnection::connect(Some(&disp)) {
                        let info = c.setup().roots.get(screen_num)
                            .map(|scr| (scr.root, scr.width_in_pixels, scr.height_in_pixels));
                        if let Some((root, w, h)) = info {
                            conn = Some((c, root, w, h));
                        }
                    }
                }

                let Some((c, root, scr_w, scr_h)) = conn.as_ref() else {
                    continue;
                };

                let mut failed = false;
                if let Some((nx, ny)) = pending_abs {
                    let px = norm_to_pixel(nx, *scr_w);
                    let py = norm_to_pixel(ny, *scr_h);
                    if xtest::fake_input(c, MOTION_NOTIFY_EVENT, 0, x11rb::CURRENT_TIME, *root, px, py, 0).is_err() {
                        failed = true;
                    }
                }

                if !failed && (pending_dx != 0 || pending_dy != 0) {
                    let dx = pending_dx.clamp(-800, 800) as i16;
                    let dy = pending_dy.clamp(-800, 800) as i16;
                    if xtest::fake_input(c, MOTION_NOTIFY_EVENT, 1, x11rb::CURRENT_TIME, x11rb::NONE, dx, dy, 0).is_err() {
                        failed = true;
                    }
                }

                for cmd in actions {
                    if failed {
                        break;
                    }
                    match cmd {
                        InputCommand::ClickAbsNorm { btn, nx, ny } => {
                            let px = norm_to_pixel(nx, *scr_w);
                            let py = norm_to_pixel(ny, *scr_h);
                            if xtest::fake_input(c, MOTION_NOTIFY_EVENT, 0, x11rb::CURRENT_TIME, *root, px, py, 0).is_err()
                                || xtest::fake_input(c, BUTTON_PRESS_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                || xtest::fake_input(c, BUTTON_RELEASE_EVENT, btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                            {
                                failed = true;
                            }
                        }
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
                            for _ in 0..dy.abs().min(8) {
                                if xtest::fake_input(c, BUTTON_PRESS_EVENT, v_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                    || xtest::fake_input(c, BUTTON_RELEASE_EVENT, v_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                {
                                    failed = true;
                                    break;
                                }
                            }
                            if !failed {
                                let h_btn = if dx > 0 { 7u8 } else { 6u8 };
                                for _ in 0..dx.abs().min(8) {
                                    if xtest::fake_input(c, BUTTON_PRESS_EVENT, h_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                        || xtest::fake_input(c, BUTTON_RELEASE_EVENT, h_btn, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).is_err()
                                    {
                                        failed = true;
                                        break;
                                    }
                                }
                            }
                        }
                        InputCommand::Move { .. } | InputCommand::MoveAbsNorm { .. } => {}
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
        let cdx = dx.clamp(-800, 800) as i16;
        let cdy = dy.clamp(-800, 800) as i16;
        if cdx != 0 || cdy != 0 {
            let _ = self.tx.send(InputCommand::Move { dx: cdx, dy: cdy });
        }
    }

    pub fn move_abs_norm(&self, nx: u16, ny: u16) {
        let _ = self.tx.send(InputCommand::MoveAbsNorm { nx, ny });
    }

    pub fn click_abs_norm(&self, btn: u8, nx: u16, ny: u16) {
        if (1..=3).contains(&btn) {
            let _ = self.tx.send(InputCommand::ClickAbsNorm { btn, nx, ny });
        }
    }

    pub fn click(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            self.click_code(code);
        }
    }

    pub fn click_code(&self, code: u8) {
        if (1..=7).contains(&code) {
            let _ = self.tx.send(InputCommand::Click(code));
        }
    }

    pub fn button_down(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            self.button_down_code(code);
        }
    }

    pub fn button_down_code(&self, code: u8) {
        if (1..=3).contains(&code) {
            let _ = self.tx.send(InputCommand::ButtonDown(code));
        }
    }

    pub fn button_up(&self, button: &str) {
        if let Some(code) = map_button_code(button) {
            self.button_up_code(code);
        }
    }

    pub fn button_up_code(&self, code: u8) {
        if (1..=3).contains(&code) {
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
    fn maps_mouse_keys_and_norm_coords() {
        assert_eq!(map_button_code("left"), Some(1));
        assert_eq!(map_button_code("right"), Some(3));
        assert_eq!(map_key_name("enter"), Some("Return"));
        assert_eq!(map_key_name("copy"), Some("ctrl+c"));
        assert_eq!(map_key_name("rm -rf"), None);
        assert_eq!(norm_to_pixel(0, 1920), 0);
        assert_eq!(norm_to_pixel(65535, 1920), 1919);
        assert_eq!(norm_to_pixel(32768, 1080), 540);
    }
}
