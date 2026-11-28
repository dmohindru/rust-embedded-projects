#[derive(Debug, Clone, Copy, Default)]
pub struct ControllerReport {
    pub buttons: Buttons,
    pub left_stick: Joystick,
    pub right_stick: Joystick,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Buttons {}

#[derive(Debug, Clone, Copy, Default)]
pub struct Joystick {}
