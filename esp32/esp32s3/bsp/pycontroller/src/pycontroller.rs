use esp_hal::{
    gpio::{Input, InputConfig, Pull},
    peripherals::Peripherals,
};
#[derive(Debug, Clone, Copy, Default)]
pub struct ControllerReport {
    pub buttons: Buttons,
    pub left_stick: Joystick,
    pub right_stick: Joystick,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Buttons {
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub joystick_left: bool,
    pub joystick_right: bool,
    pub start: bool,
    pub back: bool,
    // pub rst: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Joystick {
    pub x: i16,
    pub y: i16,
}

struct BtnInputs {
    a_btn: Input<'static>,
    b_btn: Input<'static>,
    x_btn: Input<'static>,
    y_btn: Input<'static>,
    left_btn: Input<'static>,
    right_btn: Input<'static>,
    up_btn: Input<'static>,
    down_btn: Input<'static>,
    joystick_left_btn: Input<'static>,
    joystick_right_btn: Input<'static>,
    start_btn: Input<'static>,
    back_btn: Input<'static>,
}

struct PyController {
    btn_inputs: BtnInputs,
}

impl PyController {
    pub fn new(p: Peripherals) -> Self {
        let input_button_config = InputConfig::default().with_pull(Pull::Up);
        let a_btn = Input::new(p.GPIO16, input_button_config);
        let b_btn = Input::new(p.GPIO21, input_button_config);
        let x_btn = Input::new(p.GPIO14, input_button_config);
        let y_btn = Input::new(p.GPIO15, input_button_config);
        let left_btn = Input::new(p.GPIO12, input_button_config);
        let right_btn = Input::new(p.GPIO13, input_button_config);
        let up_btn = Input::new(p.GPIO10, input_button_config);
        let down_btn = Input::new(p.GPIO11, input_button_config);
        let joystick_left_btn = Input::new(p.GPIO6, input_button_config);
        let joystick_right_btn = Input::new(p.GPIO9, input_button_config);
        let start_btn = Input::new(p.GPIO0, input_button_config);
        let back_btn = Input::new(p.GPIO1, input_button_config);

        Self {
            btn_inputs: BtnInputs {
                a_btn,
                b_btn,
                x_btn,
                y_btn,
                left_btn,
                right_btn,
                up_btn,
                down_btn,
                joystick_left_btn,
                joystick_right_btn,
                start_btn,
                back_btn,
            },
        }
    }

    pub fn poll(&mut self) -> ControllerReport {
        let report = ControllerReport {
            left_stick: Joystick { x: 0, y: 0 },
            right_stick: Joystick { x: 0, y: 0 },
            buttons: Buttons {
                a: self.btn_inputs.a_btn.is_low(),
                b: self.btn_inputs.b_btn.is_low(),
                x: self.btn_inputs.x_btn.is_low(),
                y: self.btn_inputs.y_btn.is_low(),
                left: self.btn_inputs.left_btn.is_low(),
                right: self.btn_inputs.right_btn.is_low(),
                up: self.btn_inputs.up_btn.is_low(),
                down: self.btn_inputs.down_btn.is_low(),
                joystick_left: self.btn_inputs.joystick_left_btn.is_low(),
                joystick_right: self.btn_inputs.joystick_right_btn.is_low(),
                start: self.btn_inputs.start_btn.is_low(),
                back: self.btn_inputs.back_btn.is_low(),
            },
        };
        report
    }
}
