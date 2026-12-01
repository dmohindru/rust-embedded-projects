use esp_hal::{
    gpio::{Input, InputConfig, Pull},
    peripherals::{
        GPIO0, GPIO1, GPIO6, GPIO9, GPIO10, GPIO11, GPIO12, GPIO13, GPIO14, GPIO15, GPIO16, GPIO21,
    },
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

struct BtnInputs<'d> {
    a_btn: Input<'d>,
    b_btn: Input<'d>,
    x_btn: Input<'d>,
    y_btn: Input<'d>,
    left_btn: Input<'d>,
    right_btn: Input<'d>,
    up_btn: Input<'d>,
    down_btn: Input<'d>,
    joystick_left_btn: Input<'d>,
    joystick_right_btn: Input<'d>,
    start_btn: Input<'d>,
    back_btn: Input<'d>,
}

pub struct PyController<'d> {
    btn_inputs: BtnInputs<'d>,
}

impl<'d> PyController<'d> {
    pub fn new(
        gpio0: GPIO0<'d>,
        gpio1: GPIO1<'d>,
        gpio6: GPIO6<'d>,
        gpio9: GPIO9<'d>,
        gpio10: GPIO10<'d>,
        gpio11: GPIO11<'d>,
        gpio12: GPIO12<'d>,
        gpio13: GPIO13<'d>,
        gpio14: GPIO14<'d>,
        gpio15: GPIO15<'d>,
        gpio16: GPIO16<'d>,
        gpio21: GPIO21<'d>,
    ) -> Self {
        let input_button_config = InputConfig::default().with_pull(Pull::Up);
        let a_btn = Input::new(gpio16, input_button_config);
        let b_btn = Input::new(gpio21, input_button_config);
        let x_btn = Input::new(gpio14, input_button_config);
        let y_btn = Input::new(gpio15, input_button_config);
        let left_btn = Input::new(gpio12, input_button_config);
        let right_btn = Input::new(gpio13, input_button_config);
        let up_btn = Input::new(gpio10, input_button_config);
        let down_btn = Input::new(gpio11, input_button_config);
        let joystick_left_btn = Input::new(gpio6, input_button_config);
        let joystick_right_btn = Input::new(gpio9, input_button_config);
        let start_btn = Input::new(gpio0, input_button_config);
        let back_btn = Input::new(gpio1, input_button_config);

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

#[macro_export]
macro_rules! pycontroller {
    ($peripherals:ident) => {
        $crate::PyController::new(
            $peripherals.GPIO0,
            $peripherals.GPIO1,
            $peripherals.GPIO6,
            $peripherals.GPIO9,
            $peripherals.GPIO10,
            $peripherals.GPIO11,
            $peripherals.GPIO12,
            $peripherals.GPIO13,
            $peripherals.GPIO14,
            $peripherals.GPIO15,
            $peripherals.GPIO16,
            $peripherals.GPIO21,
        )
    };
}
