use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum InputEvent {
    KeyPress { code: String },
    KeyRelease { code: String },
    MouseMove { x: i32, y: i32 },
    MousePress { button: String },
    MouseRelease { button: String },
    MouseWheel { delta_x: i32, delta_y: i32 },
    GamepadButton { id: usize, button: u32, pressed: bool },
    GamepadAxis { id: usize, axis: u32, value: f32 },
}

#[derive(Serialize, Deserialize, Debug)]
pub enum AuthMessage {
    Auth { password: String },
    AuthOk,
    AuthFailed,
}

impl InputEvent {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}
