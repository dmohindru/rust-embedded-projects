/*
====== Logic =======
- Owns framebuffer.
- Implements embedded-graphics::DrawTarget.
- Tracks dirty regions.
- Extracts compact pixel data.
- Decides which updates to send.
- Calls the hardware driver using scratch buffer.
*/

/*
pub struct DisplayManager<D, const W: usize, const H: usize> {
    driver: D,
    framebuffer: FrameBuffer,
    dirty_regions: DirtyRegionTracker,
}
*/

/*
5. How should moving objects work?
One important detail: the display manager should not automatically assume that an old sprite needs to be erased.
The application owns that decision.
For example:

// Restore the old sprite position.
Rectangle::new(old_position, sprite_size)
    .into_styled(PrimitiveStyle::with_fill(BACKGROUND))
    .draw(&mut display)?;

// Draw the sprite at its new position.
sprite.draw(&mut display)?;

display.flush().await?;
*/

/*
6. Proposed public API
draw_iter()	Provided through DrawTarget
size()	Provided through OriginDimensions
flush()	Transfer pending framebuffer changes
clear()	Clear framebuffer and mark the screen dirty
*/

/*
7. Final module structure
display/
├── mod.rs
├── manager.rs
├── interface.rs
├── framebuffer.rs
├── dirty_region.rs
├── region_extractor.rs
└── error.rs

st7735_driver/
├── v1/
└── v2/

ili9341_driver/
└── ...
Module	Responsibility
manager.rs --	Public API, DrawTarget and flush
framebuffer.rs --	Pixel storage and pixel access
dirty_region.rs --	Track modified regions
region_extractor.rs --	Extract compact rectangular data
error.rs --	Display manager errors

*/

/*
Abstraction between Application and Display manager
- OriginDimensions
- DrawTarget
*/

/*
Abstraction between Display manager and Display driver
pub trait DisplayInterface {
    type Error;

    async fn update_rect(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        data: &[u8],
    ) -> Result<(), Self::Error>;
}
*/

/*
Final Design
Boundary	Abstraction
Application → Display Manager	embedded-graphics::DrawTarget
Display Manager → Driver	DisplayInterface
Driver → Hardware	SPI / GPIO / Embassy
*/

#[cfg(test)]
use core::fmt;

use crate::display::Present;
use crate::display_driver::frame_buffer::FrameBufferInterface;
use embedded_graphics::{
    geometry::{OriginDimensions, Size},
    Pixel,
};
use embedded_graphics_core::draw_target::DrawTarget;

const DIRTY_REGION_W: usize = 8;
const DIRTY_REGION_H: usize = 8;
const MAX_DIRTY_ROWS: usize = 64;

const fn div_ceil(value: usize, divisor: usize) -> usize {
    (value + divisor - 1) / divisor
}

pub struct DisplayManager<D: Present, FB: FrameBufferInterface> {
    device: D,
    frame_buffer: FB,
    // dirty_rect_width: usize,
    // dirty_rect_heigh: usize,
    dirty_regions: [u64; MAX_DIRTY_ROWS],
}

impl<D: Present, FB: FrameBufferInterface> DisplayManager<D, FB> {
    pub fn new(device: D, frame_buffer: FB) -> Self {
        assert!(FB::WIDTH.div_ceil(DIRTY_REGION_W) <= 64);
        assert!(FB::HEIGHT.div_ceil(DIRTY_REGION_H) <= MAX_DIRTY_ROWS);

        Self {
            device,
            frame_buffer,
            // dirty_rect_width: DIRTY_REGION_W,
            // dirty_rect_heigh: DIRTY_REGION_H,
            dirty_regions: [0; MAX_DIRTY_ROWS],
        }
    }
}

impl<D: Present, FB: FrameBufferInterface> DrawTarget for DisplayManager<D, FB> {
    type Error = core::convert::Infallible;
    type Color = FB::Color;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        todo!()
    }
}

impl<D: Present, FB: FrameBufferInterface> OriginDimensions for DisplayManager<D, FB> {
    fn size(&self) -> Size {
        Size::new(FB::WIDTH as u32, FB::HEIGHT as u32)
    }
}

/*
====== Logic to implement =======
1. Draw Target Ops
 - A pixel is set in frame buffer
 - As per the pixel coordinates a region is marked dirty in which pixel falls

 2. Present ops (when dirty regions are flushed to display device)
  - Iterate through all dirty regions
  - For each identified dirty regions
    - Build coordinates of dirty region rectangle window
    - Build dirty region tightly packed frame data to be sent to display device
    - Send update command to display device with target screen coordinates and frame data
    - Mark dirty region as clean now
*/

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    #[should_panic]
    fn should_panic_if_frame_buffer_width_is_greater_allowed_dirty_region_columns() {
        let invalid_frame_buffer = MockFrameBuffer::<1000, 100, 0, 0>::new();
        let _display_manager = DisplayManager::new(FakeDevice, invalid_frame_buffer);
    }

    #[test]
    #[should_panic]
    fn should_panic_if_frame_buffer_height_is_greater_allowed_dirty_region_rows() {
        let invalid_frame_buffer = MockFrameBuffer::<100, 1000, 0, 0>::new();
        let _display_manager = DisplayManager::new(FakeDevice, invalid_frame_buffer);
    }

    #[test]
    fn should_create_display_manager_with_fields_initialized_properly() {
        todo!()
    }

    // MockFrameBuffer
    struct MockFrameBuffer<const H: usize, const W: usize, const BYTES: usize, const STRIDE: usize> {
        frame_data: [u8; BYTES],
    }

    impl<const H: usize, const W: usize, const BYTES: usize, const STRIDE: usize>
        MockFrameBuffer<H, W, BYTES, STRIDE>
    {
        fn new() -> Self {
            Self {
                frame_data: [0; BYTES],
            }
        }
    }

    impl<const H: usize, const W: usize, const BYTES: usize, const STRIDE: usize>
        FrameBufferInterface for MockFrameBuffer<H, W, BYTES, STRIDE>
    {
        type Color = embedded_graphics::pixelcolor::BinaryColor;
        const HEIGHT: usize = H;
        const WIDTH: usize = W;
        const STRIDE: usize = STRIDE;

        fn set_pixel(&mut self, _x: usize, _y: usize, _color: Self::Color) {
            todo!()
        }

        fn clear_frame_data(&mut self) {
            todo!()
        }

        fn frame_data(&self) -> &[u8] {
            todo!()
        }
    }

    // Mock Device
    #[derive(Debug, PartialEq, Eq)]
    struct DeviceError;

    impl fmt::Display for DeviceError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!()
        }
    }
    impl core::error::Error for DeviceError {}

    struct FakeDevice;

    impl Present for FakeDevice {
        type PresentError = DeviceError;

        async fn present(&mut self) -> Result<(), Self::PresentError> {
            todo!()
        }

        async fn update_rect(
            &mut self,
            x: u16,
            y: u16,
            width: u16,
            height: u16,
            data: &[u8],
        ) -> Result<(), Self::PresentError> {
            todo!()
        }
    }
}
