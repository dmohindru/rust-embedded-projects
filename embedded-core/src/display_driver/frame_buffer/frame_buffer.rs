use crate::display_driver::frame_buffer::{FrameBufferInterface, PixelFormat, PixelLayout};
use core::marker::PhantomData;

pub struct FrameBuffer<
    const WIDTH: usize,
    const HEIGHT: usize,
    const BYTES: usize,
    const STRIDE: usize,
    L,
    P,
> where
    L: PixelLayout,
    P: PixelFormat,
{
    pixels: [u8; BYTES],
    _marker: PhantomData<(L, P)>,
}

impl<const WIDTH: usize, const HEIGHT: usize, const BYTES: usize, const STRIDE: usize, L, P>
    FrameBuffer<WIDTH, HEIGHT, BYTES, STRIDE, L, P>
where
    L: PixelLayout,
    P: PixelFormat,
{
    pub fn new() -> Self {
        Self {
            pixels: [0; BYTES],
            _marker: PhantomData,
        }
    }
    pub fn set_pixel(&mut self, x: usize, y: usize, color: P::Color) {
        let encoded = P::encode(color);

        L::write_pixel(&mut self.pixels, WIDTH, x, y, encoded);
    }

    pub fn pixel(&self, x: usize, y: usize) -> P::Color {
        let encoded = L::read_pixel(&self.pixels, WIDTH, x, y);

        P::decode(encoded)
    }

    pub fn frame_data(&self) -> &[u8] {
        &self.pixels
    }

    pub fn clear_frame_data(&mut self) {
        self.pixels.fill(0);
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, const BYTES: usize, const STRIDE: usize, L, P>
    FrameBufferInterface for FrameBuffer<WIDTH, HEIGHT, BYTES, STRIDE, L, P>
where
    L: PixelLayout,
    P: PixelFormat,
{
    type Color = P::Color;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const STRIDE: usize = STRIDE;

    fn set_pixel(&mut self, x: usize, y: usize, color: Self::Color) {
        FrameBuffer::set_pixel(self, x, y, color);
    }

    fn frame_data(&self) -> &[u8] {
        FrameBuffer::frame_data(self)
    }

    fn clear_frame_data(&mut self) {
        FrameBuffer::clear_frame_data(self);
    }

    // fn width(&self) -> usize {
    //     WIDTH
    // }

    // fn height(&self) -> usize {
    //     HEIGHT
    // }
}
