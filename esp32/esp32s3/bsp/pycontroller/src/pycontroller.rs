use esp_hal::{
    Blocking,
    analog::adc::{Adc, AdcConfig, AdcPin, Attenuation},
    gpio::{Input, InputConfig, Pull},
    peripherals::{
        ADC1, GPIO0, GPIO1, GPIO4, GPIO5, GPIO6, GPIO7, GPIO8, GPIO9, GPIO10, GPIO11, GPIO12,
        GPIO13, GPIO14, GPIO15, GPIO16, GPIO21,
    },
};

use embedded_core::analogue::{LinearRangeMapper, OutputRange, RangeMapper, RawInputs};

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
    pub x: u16,
    pub y: u16,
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
    adc: Adc<'d, ADC1<'d>, Blocking>,
    btn_inputs: BtnInputs<'d>,
    joystick_left_x: AdcPin<GPIO4<'d>, ADC1<'d>>,
    joystick_left_y: AdcPin<GPIO5<'d>, ADC1<'d>>,
    joystick_right_x: AdcPin<GPIO7<'d>, ADC1<'d>>,
    joystick_right_y: AdcPin<GPIO8<'d>, ADC1<'d>>,
    joystick_left_x_mapper: LinearRangeMapper,
    joystick_left_y_mapper: LinearRangeMapper,
    joystick_right_x_mapper: LinearRangeMapper,
    joystick_right_y_mapper: LinearRangeMapper,
}

impl<'d> PyController<'d> {
    pub fn new(
        gpio0: GPIO0<'d>,
        gpio1: GPIO1<'d>,
        gpio4: GPIO4<'d>,
        gpio5: GPIO5<'d>,
        gpio6: GPIO6<'d>,
        gpio7: GPIO7<'d>,
        gpio8: GPIO8<'d>,
        gpio9: GPIO9<'d>,
        gpio10: GPIO10<'d>,
        gpio11: GPIO11<'d>,
        gpio12: GPIO12<'d>,
        gpio13: GPIO13<'d>,
        gpio14: GPIO14<'d>,
        gpio15: GPIO15<'d>,
        gpio16: GPIO16<'d>,
        gpio21: GPIO21<'d>,
        adc1: ADC1<'d>,
    ) -> Self {
        // Input buttons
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

        // Joystick ADC pins
        let mut adc_config = AdcConfig::new();
        let joy_left_x = adc_config.enable_pin(gpio4, Attenuation::_11dB);
        let joy_left_y = adc_config.enable_pin(gpio5, Attenuation::_11dB);
        let joy_right_x = adc_config.enable_pin(gpio7, Attenuation::_11dB);
        let joy_right_y = adc_config.enable_pin(gpio8, Attenuation::_11dB);
        let adc = Adc::new(adc1, adc_config);

        // Mappers
        let joystick_left_x_mapper = LinearRangeMapper::new(
            RawInputs {
                low: 1965,
                mid: 2460,
                high: 2990,
            },
            OutputRange { low: 0, high: 1024 },
        );

        let joystick_left_y_mapper = LinearRangeMapper::new(
            RawInputs {
                low: 1960,
                mid: 2450,
                high: 2910,
            },
            OutputRange { low: 0, high: 1024 },
        );

        let joystick_right_x_mapper = LinearRangeMapper::new(
            RawInputs {
                low: 1965,
                mid: 2420,
                high: 2900,
            },
            OutputRange { low: 0, high: 1024 },
        );

        let joystick_right_y_mapper = LinearRangeMapper::new(
            RawInputs {
                low: 1965,
                mid: 2430,
                high: 2840,
            },
            OutputRange { low: 0, high: 1024 },
        );

        Self {
            adc: adc,
            joystick_left_x: joy_left_x,
            joystick_left_y: joy_left_y,
            joystick_right_x: joy_right_x,
            joystick_right_y: joy_right_y,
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
            joystick_left_x_mapper,
            joystick_left_y_mapper,
            joystick_right_x_mapper,
            joystick_right_y_mapper,
        }
    }

    pub fn poll(&mut self) -> ControllerReport {
        let joy_left_x = nb::block!(self.adc.read_oneshot(&mut self.joystick_left_x)).unwrap();
        let joy_left_y = nb::block!(self.adc.read_oneshot(&mut self.joystick_left_y)).unwrap();
        let joy_right_x = nb::block!(self.adc.read_oneshot(&mut self.joystick_right_x)).unwrap();
        let joy_right_y = nb::block!(self.adc.read_oneshot(&mut self.joystick_right_y)).unwrap();
        let report = ControllerReport {
            left_stick: Joystick {
                x: self.joystick_left_x_mapper.map_value(joy_left_x),
                y: self.joystick_left_y_mapper.map_value_inverted(joy_left_y),
            },
            right_stick: Joystick {
                x: self.joystick_right_x_mapper.map_value(joy_right_x),
                y: self.joystick_right_y_mapper.map_value_inverted(joy_right_y),
            },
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
            $peripherals.GPIO4,
            $peripherals.GPIO5,
            $peripherals.GPIO6,
            $peripherals.GPIO7,
            $peripherals.GPIO8,
            $peripherals.GPIO9,
            $peripherals.GPIO10,
            $peripherals.GPIO11,
            $peripherals.GPIO12,
            $peripherals.GPIO13,
            $peripherals.GPIO14,
            $peripherals.GPIO15,
            $peripherals.GPIO16,
            $peripherals.GPIO21,
            $peripherals.ADC1,
        )
    };
}

/*
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    analog::adc::{Adc, AdcConfig, Attenuation},
    interrupt::software::SoftwareInterruptControl,
    timer::timg::TimerGroup,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Initialize the Embassy async runtime via esp-rtos
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_int = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_int.software_interrupt0);

    // Configure ADC1 on GPIO1 with 11dB attenuation (reads up to ~3.1V)
    let mut adc1_config = AdcConfig::new();
    let mut adc_pin = adc1_config.enable_pin(peripherals.GPIO1, Attenuation::_11dB);
    let mut adc1 = Adc::new(peripherals.ADC1, adc1_config);

    loop {
        // Trigger a single 12-bit conversion (0 - 4095)
        let raw_value: u16 = nb::block!(adc1.read_oneshot(&mut adc_pin)).unwrap();
        println!("ADC1 GPIO1 raw reading: {}", raw_value);

        Timer::after(Duration::from_millis(500)).await;
    }
}

*/
