mod command;
pub mod v1;
pub mod v2;

use crate::display_driver::frame_buffer::{FrameBuffer, Rgb565PixelFormat, Rgb565PixelLayout};
pub use command::ColorFormat;
use heapless::String;

pub type St7735Rgb565FrameBuffer<
    const WIDTH: usize,
    const HEIGHT: usize,
    const BYTES: usize,
    const STRIDE: usize,
> = FrameBuffer<WIDTH, HEIGHT, BYTES, STRIDE, Rgb565PixelLayout, Rgb565PixelFormat>;

#[derive(Debug)]
pub enum Error<SpiError, DcError, RstError> {
    Spi(SpiError),
    Dc(DcError),
    Reset(RstError),
    Coordinates(String<64>),
    DataBuffer(String<64>),
}
