#![no_std]
#![no_main]

use defmt::info;
use embassy_embedded_hal::shared_bus::asynch::spi::SpiDevice;
use embassy_executor::Spawner;
use embassy_futures::select::{select3, Either3};
use embassy_nrf::{
    bind_interrupts,
    gpio::{Input, Level, Output, OutputDrive, Pull},
    peripherals,
    spim::{self, Spim},
};
use embassy_sync::{
    blocking_mutex::raw::{NoopRawMutex, ThreadModeRawMutex},
    channel::{Channel, Receiver, Sender},
    mutex::Mutex,
    signal::Signal,
};
use embassy_time::{Delay, Timer};
use embedded_core::{
    cursor::StepCursorCircular,
    display::manager::v1::DisplayManager,
    display_driver::st7735_driver::{v2::St7735, St7735Rgb565FrameBuffer},
    frame::Direction,
    input_device::make_code_input::MakeCodeInput,
    output::NoopOutputPin,
    service::bouncing_ball::BouncingBall,
    shift_register::Hc165,
};
use embedded_graphics::pixelcolor::{Rgb565, RgbColor};

use static_cell::StaticCell;
use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    TWISPI0 =>
        spim::InterruptHandler<peripherals::TWISPI0>;
});

type MySpi = Spim<'static, peripherals::TWISPI0>;
type SpiBus = Mutex<NoopRawMutex, MySpi>;
type St7735SpiDevice = SpiDevice<'static, NoopRawMutex, MySpi, NoopOutputPin>;
type St7735Driver = St7735<St7735SpiDevice, Output<'static>, Output<'static>, Delay, WIDTH, HEIGHT>;
type FrameBufferType = St7735Rgb565FrameBuffer<WIDTH, HEIGHT, BYTES, STRIDE>;
type DisplayManagerType = DisplayManager<St7735Driver, FrameBufferType>;

type BouncingBallType = BouncingBall<DisplayManagerType, WIDTH, HEIGHT, Rgb565>;
type MakeCodeInputType = MakeCodeInput<Hc165<Input<'static>, Output<'static>, Delay>>;

static BOUNCING_BALL: StaticCell<BouncingBallType> = StaticCell::new();
const CHANNEL_SIZE: usize = 1;
static SPI_BUS: StaticCell<SpiBus> = StaticCell::new();
static CHANNEL: Channel<ThreadModeRawMutex, Direction, CHANNEL_SIZE> = Channel::new();
static APP_STATE_SIGNAL: Signal<ThreadModeRawMutex, ()> = Signal::new();

const WIDTH: usize = 128;
const HEIGHT: usize = 160;
const BYTES: usize = WIDTH * HEIGHT * 2;
const STRIDE: usize = WIDTH * 2;

#[embassy_executor::task]
async fn read_input_task(
    mut make_code_input: MakeCodeInputType,
    delay_sender: Sender<'static, ThreadModeRawMutex, Direction, CHANNEL_SIZE>,
) {
    loop {
        let report = make_code_input.read_input_report().await.unwrap();
        if report.menu_btn_pressed {
            APP_STATE_SIGNAL.signal(());
        }
        if report.a_btn_pressed {
            // Increase delay
            delay_sender.send(Direction::Right).await;
        }
        if report.b_btn_pressed {
            // Decrease delay
            delay_sender.send(Direction::Left).await;
        }
    }
}

#[embassy_executor::task]
async fn animation_task(
    bouncing_ball: &'static mut BouncingBall<DisplayManagerType, WIDTH, HEIGHT, Rgb565>,
    delay_receiver: Receiver<'static, ThreadModeRawMutex, Direction, CHANNEL_SIZE>,
) {
    bouncing_ball.init().await.unwrap();
    let mut animation_running = true;
    let mut delay_cursor = StepCursorCircular::new(100, 20, 20, 5);

    loop {
        let app_state_future = APP_STATE_SIGNAL.wait();
        let timer_future = Timer::after_millis(delay_cursor.current_value() as u64);
        let delay_future = delay_receiver.receive();

        match select3(app_state_future, timer_future, delay_future).await {
            Either3::First(_) => {
                animation_running = !animation_running;
            }
            Either3::Second(_) => {
                if animation_running {
                    bouncing_ball.update().await.unwrap();
                }
            }
            Either3::Third(direction) => delay_cursor.move_step(direction),
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());

    // ***Configure SPI and ST7735 display.***
    let mut config = spim::Config::default();
    // config.frequency = spim::Frequency::M1;
    config.frequency = spim::Frequency::M8;
    config.mode = embedded_hal::spi::MODE_0;

    // LCD_MOSI: P15 - P0.13
    // LCD_SCLK: P13 - P0.17
    // LCD_DC: P8 - P0.10
    // LCDRST: P16 - P1.02

    let spi = Spim::new_txonly(p.TWISPI0, Irqs, p.P0_17, p.P0_13, config);

    let rst = Output::new(p.P1_02, Level::High, OutputDrive::Standard);
    let dc = Output::new(p.P0_10, Level::Low, OutputDrive::Standard);

    // Put the raw SPI bus behind the async mutex.
    let spi_bus = SPI_BUS.init(Mutex::new(spi));

    // Wrap the bus as an embedded-hal-async SpiDevice.
    let spi_device = SpiDevice::new(spi_bus, NoopOutputPin);

    let mut st7735_driver: St7735Driver = St7735::new(spi_device, dc, rst, Delay);
    info!("About to send Initialization commands");

    // ***Configure Input device ***
    let shift_load = Output::new(p.P0_09, Level::High, OutputDrive::Standard);
    let clk = Output::new(p.P1_00, Level::High, OutputDrive::Standard);
    let data_in = Input::new(p.P0_01, Pull::Down);
    let hc165_device = Hc165::new(shift_load, clk, data_in, Delay, 4).unwrap();
    let make_code_input = MakeCodeInput::new(hc165_device);

    // *** Sender & Receiver ***
    let input_btn_sender = CHANNEL.sender();
    let input_btn_receiver = CHANNEL.receiver();

    st7735_driver.initialize().await.unwrap();
    info!("Initialization command sent");

    let bouncing_ball = BOUNCING_BALL.init_with(|| {
        let frame_buffer = FrameBufferType::new();

        let display_manager = DisplayManager::new(st7735_driver, frame_buffer);

        BouncingBall::new(display_manager, 10, 4, Rgb565::YELLOW, Rgb565::RED)
    });

    spawner
        .spawn(animation_task(bouncing_ball, input_btn_receiver))
        .unwrap();
    spawner
        .spawn(read_input_task(make_code_input, input_btn_sender))
        .unwrap();
}
