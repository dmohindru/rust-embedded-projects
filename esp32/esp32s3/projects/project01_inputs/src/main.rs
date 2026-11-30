#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::Timer;

use esp_backtrace as _;
use esp_println as _;

use esp_hal::{
    Config, clock::CpuClock, init, interrupt::software::SoftwareInterruptControl,
    timer::timg::TimerGroup,
};
use esp_rtos::start;
use pycontroller::PyController;

extern crate alloc;
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    // =========== Initialization ===============
    let config = Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = init(config);
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_interrupt = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    start(timg0.timer0, sw_interrupt.software_interrupt0);
    info!("Embassy initialized!");
    // =========== Application ===============
    let mut pycontroller = PyController::new(
        peripherals.GPIO0,
        peripherals.GPIO1,
        peripherals.GPIO6,
        peripherals.GPIO9,
        peripherals.GPIO10,
        peripherals.GPIO11,
        peripherals.GPIO12,
        peripherals.GPIO13,
        peripherals.GPIO14,
        peripherals.GPIO15,
        peripherals.GPIO16,
        peripherals.GPIO21,
    );

    loop {
        info!("----Input Report ----");
        let report = pycontroller.poll();
        info!("a_btn: {}", report.buttons.a);
        info!("b_btn: {}", report.buttons.b);
        info!("x_btn: {}", report.buttons.x);
        info!("y_btn: {}", report.buttons.y);
        info!("up_btn: {}", report.buttons.up);
        info!("down_btn: {}", report.buttons.down);
        info!("left_btn: {}", report.buttons.left);
        info!("right_btn: {}", report.buttons.right);
        info!("joystick_left_btn: {}", report.buttons.joystick_left);
        info!("joystick_right_btn: {}", report.buttons.joystick_right);
        info!("start_btn: {}", report.buttons.start);
        info!("back_btn: {}", &&report.buttons.back);
        info!("----------------------");
        Timer::after_millis(500).await;
    }
}
