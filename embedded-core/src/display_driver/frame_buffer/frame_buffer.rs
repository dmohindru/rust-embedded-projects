use crate::display_driver::frame_buffer::{FrameBufferInterface, PixelFormat, PixelLayout};
use core::marker::PhantomData;

const DIRTY_REGION_WIDTH: usize = 8;
const DIRTY_REGION_HEIGHT: usize = 8;
const MAX_BITS_PER_PIXEL: usize = 24;

const REGION_BUFFER_SIZE: usize =
    (DIRTY_REGION_WIDTH * DIRTY_REGION_HEIGHT * MAX_BITS_PER_PIXEL + 7) / 8;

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
    // TODO: Allocate max size of scratch buffer
    pixels: [u8; BYTES],
    region_buffer: [u8; REGION_BUFFER_SIZE],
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
            region_buffer: [0; REGION_BUFFER_SIZE],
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

    fn dirty_region_buffer_size(&self) -> usize {
        P::BITS_PER_PIXEL * DIRTY_REGION_WIDTH * DIRTY_REGION_HEIGHT / 8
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

    fn extract_region(&mut self, x: usize, y: usize) -> &[u8] {
        todo!()
    }

    fn dirty_region_buffer_size(&self) -> usize {
        FrameBuffer::dirty_region_buffer_size(self)
    }
}
