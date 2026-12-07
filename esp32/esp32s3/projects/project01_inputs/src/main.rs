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
use pycontroller::pycontroller;

extern crate alloc;
esp_bootloader_esp_idf::esp_app_desc!();

// for having timestamp in defmt logs
defmt::timestamp!(
    "{=u64:us}",
    esp_hal::time::Instant::now()
        .duration_since_epoch()
        .as_micros()
);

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

    let mut pycontroller = pycontroller!(peripherals);

    loop {
        let report = pycontroller.poll();
        info!("-----------------------------");
        info!(
            "a: {} | b: {} | x: {} | y: {} | up: {} | down: {} | left: {} | right: {} | joy_left: {} | joy_right: {} | start: {} | back: {}",
            report.buttons.a,
            report.buttons.b,
            report.buttons.x,
            report.buttons.y,
            report.buttons.up,
            report.buttons.down,
            report.buttons.left,
            report.buttons.right,
            report.buttons.joystick_left,
            report.buttons.joystick_right,
            report.buttons.start,
            report.buttons.back,
        );
        info!(
            "joy_left_x: {} | joy_left_y: {} | joy_right_x: {} | joy_right_y: {}",
            report.left_stick.x, report.left_stick.y, report.right_stick.x, report.right_stick.y
        );
        Timer::after_millis(500).await;
    }
}
