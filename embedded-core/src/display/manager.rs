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

pub struct DisplayManager<D: Present, FB: FrameBufferInterface> {
    device: D,
    frame_buffer: FB,
    max_dirty_region_bits: usize,
    max_dirty_region_rows: usize,
    dirty_regions: [u64; MAX_DIRTY_ROWS],
}

impl<D: Present, FB: FrameBufferInterface> DisplayManager<D, FB> {
    pub fn new(device: D, frame_buffer: FB) -> Self {
        assert!(FB::WIDTH.div_ceil(DIRTY_REGION_W) <= 64);
        assert!(FB::HEIGHT.div_ceil(DIRTY_REGION_H) <= MAX_DIRTY_ROWS);

        Self {
            device,
            frame_buffer,
            max_dirty_region_bits: FB::WIDTH / DIRTY_REGION_W,
            max_dirty_region_rows: FB::HEIGHT / DIRTY_REGION_H,
            dirty_regions: [0; MAX_DIRTY_ROWS],
        }
    }

    fn set_region_dirty(&mut self, x: usize, y: usize) {
        let byte = y / DIRTY_REGION_H;
        let bit = x / DIRTY_REGION_W;
        let byte_value = &mut self.dirty_regions[byte];
        *byte_value = *byte_value | (1 << bit);
    }

    fn reset_dirty_regions(&mut self) {
        self.dirty_regions = [0; MAX_DIRTY_ROWS];
    }
}

impl<D: Present, FB: FrameBufferInterface> DrawTarget for DisplayManager<D, FB> {
    type Error = core::convert::Infallible;
    type Color = FB::Color;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(coord, color) in pixels {
            let x = coord.x as usize;
            let y = coord.y as usize;
            self.frame_buffer.set_pixel(x, y, color);
            self.set_region_dirty(x, y);
        }
        Ok(())
    }
}

impl<D: Present, FB: FrameBufferInterface> OriginDimensions for DisplayManager<D, FB> {
    fn size(&self) -> Size {
        Size::new(FB::WIDTH as u32, FB::HEIGHT as u32)
    }
}

impl<D: Present, FB: FrameBufferInterface> Present for DisplayManager<D, FB> {
    type PresentError = D::PresentError;

    async fn present(&mut self) -> Result<(), Self::PresentError> {
        /*
        1. Identify dirty regions.

        2. For each dirty region:
           a. Calculate required output buffer size.
           b. Ask framebuffer to extract region data.
           c. Send extracted data to display device.

        3. Clear dirty region tracking.
        */
        for row_no in 0..self.max_dirty_region_rows {
            let dirty_row_byte = self.dirty_regions[row_no];
            // No need to check whole row if no region has been marked as dirty
            if dirty_row_byte == 0 {
                continue;
            }

            // Some region(s) marked as extract those region and send update to device drivers
            for bit_no in 0..self.max_dirty_region_bits {
                let is_bit_set = (dirty_row_byte >> bit_no) & 0x01 == 0x01;
                if is_bit_set {
                    let dirty_region_x = bit_no * DIRTY_REGION_W;
                    let dirty_region_y = row_no * DIRTY_REGION_H;
                    let dirty_region_bytes = self
                        .frame_buffer
                        .extract_region(dirty_region_x, dirty_region_y);
                    self.device
                        .update_rect(
                            dirty_region_x as u16,
                            dirty_region_y as u16,
                            DIRTY_REGION_W as u16,
                            DIRTY_REGION_H as u16,
                            dirty_region_bytes,
                        )
                        .await?;
                }
            }
        }
        self.reset_dirty_regions();
        Ok(())
    }

    async fn update_rect(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        data: &[u8],
    ) -> Result<(), Self::PresentError> {
        self.device.update_rect(x, y, width, height, data).await
    }
}

#[cfg(test)]
mod tests {

    const DIRTY_REGION_BYTES: usize = DIRTY_REGION_W * DIRTY_REGION_H / 8;

    use std::collections::vec_deque::VecDeque;

    use super::*;
    use embedded_graphics::{
        geometry::Point,
        pixelcolor::BinaryColor,
        primitives::{Primitive, PrimitiveStyleBuilder, Rectangle},
        Drawable, Pixel,
    };

    const MOCK_DISPLAY_WIDTH: usize = 96;
    const MOCK_DISPLAY_HEIGHT: usize = 96;
    const MOCK_DISPLAY_BYTES: usize = 1152;
    const MOCK_DISPLAY_STRIDE: usize = 12;

    type MockFrameBufferType = MockFrameBuffer<
        MOCK_DISPLAY_HEIGHT,
        MOCK_DISPLAY_WIDTH,
        MOCK_DISPLAY_BYTES,
        MOCK_DISPLAY_STRIDE,
    >;

    #[test]
    #[should_panic]
    fn should_panic_if_frame_buffer_width_is_greater_allowed_dirty_region_columns() {
        let invalid_frame_buffer = MockFrameBuffer::<1000, 100, 0, 0>::new();
        let _display_manager = DisplayManager::new(MockDevice::new(), invalid_frame_buffer);
    }

    #[test]
    #[should_panic]
    fn should_panic_if_frame_buffer_height_is_greater_allowed_dirty_region_rows() {
        let invalid_frame_buffer = MockFrameBuffer::<100, 1000, 0, 0>::new();
        let _display_manager = DisplayManager::new(MockDevice::new(), invalid_frame_buffer);
    }

    #[test]
    fn should_create_display_manager_with_fields_initialized_properly() {
        let mut display_manager = get_display_manager();

        // Set bits
        draw_pixel(0, 0, BinaryColor::On, &mut display_manager);
        draw_pixel(
            MOCK_DISPLAY_WIDTH - 1,
            0,
            BinaryColor::On,
            &mut display_manager,
        );
        draw_pixel(
            0,
            MOCK_DISPLAY_HEIGHT - 1,
            BinaryColor::On,
            &mut display_manager,
        );
        draw_pixel(
            MOCK_DISPLAY_WIDTH - 1,
            MOCK_DISPLAY_HEIGHT - 1,
            BinaryColor::On,
            &mut display_manager,
        );

        // assert relevant bit are set
        let byte = display_manager.frame_buffer.frame_data[0].clone();
        assert_eq!(0x01, byte);
        let byte = display_manager.frame_buffer.frame_data[11].clone();
        assert_eq!(0x80, byte);
        let byte = display_manager.frame_buffer.frame_data[1140].clone();
        assert_eq!(0x01, byte);
        let byte = display_manager.frame_buffer.frame_data[1151].clone();
        assert_eq!(0x80, byte);

        // Clear bits
        draw_pixel(0, 0, BinaryColor::Off, &mut display_manager);
        draw_pixel(
            MOCK_DISPLAY_WIDTH - 1,
            0,
            BinaryColor::Off,
            &mut display_manager,
        );
        draw_pixel(
            0,
            MOCK_DISPLAY_HEIGHT - 1,
            BinaryColor::Off,
            &mut display_manager,
        );
        draw_pixel(
            MOCK_DISPLAY_WIDTH - 1,
            MOCK_DISPLAY_HEIGHT - 1,
            BinaryColor::Off,
            &mut display_manager,
        );

        // assert relevant bit are set
        let byte = display_manager.frame_buffer.frame_data[0].clone();
        assert_eq!(0x00, byte);
        let byte = display_manager.frame_buffer.frame_data[11].clone();
        assert_eq!(0x00, byte);
        let byte = display_manager.frame_buffer.frame_data[1140].clone();
        assert_eq!(0x00, byte);
        let byte = display_manager.frame_buffer.frame_data[1151].clone();
        assert_eq!(0x00, byte);
    }

    #[test]
    fn should_mark_dirty_regions_for_any_framebuffer_update_ops() {
        let mut display_manager = get_display_manager();
        draw_square(0, 0, 10, BinaryColor::On, &mut display_manager);
        draw_square(85, 0, 10, BinaryColor::On, &mut display_manager);
        draw_square(0, 85, 10, BinaryColor::On, &mut display_manager);
        draw_square(85, 85, 10, BinaryColor::On, &mut display_manager);

        // Dirty Region bytes
        let byte = display_manager.dirty_regions[0];
        assert_eq!(0xC03, byte);

        let byte = display_manager.dirty_regions[1];
        assert_eq!(0xC03, byte);

        let byte = display_manager.dirty_regions[10];
        assert_eq!(0xC03, byte);

        let byte = display_manager.dirty_regions[11];
        assert_eq!(0xC03, byte);
    }

    #[tokio::test]
    async fn should_send_right_dirty_region_with_data_to_display_device() {
        let mut display_manager = get_display_manager();

        draw_square(0, 0, 10, BinaryColor::On, &mut display_manager);
        draw_square(86, 86, 10, BinaryColor::On, &mut display_manager);

        display_manager.present().await.unwrap();

        // Check for dirty region and data
        let mut dirty_region = VecDeque::from(display_manager.device.arguments);

        // Check for number of dirty regions
        assert_eq!(8, dirty_region.len());

        // First Dirty region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(0, region.x);
        assert_eq!(0, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            region.data
        );

        // Second Dirty region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(8, region.x);
        assert_eq!(0, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03],
            region.data
        );

        // Third Dirty region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(0, region.x);
        assert_eq!(8, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            region.data
        );

        // Forth Dirty Region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(8, region.x);
        assert_eq!(8, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0x03, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            region.data
        );

        // Fifth Dirty Region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(80, region.x);
        assert_eq!(80, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0xC0],
            region.data
        );

        // Sixth Dirty Region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(88, region.x);
        assert_eq!(80, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF],
            region.data
        );

        // Seventh Dirty Region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(80, region.x);
        assert_eq!(88, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0, 0xC0],
            region.data
        );

        // Eighth Dirty Region
        let region = dirty_region.pop_front().unwrap();
        assert_eq!(88, region.x);
        assert_eq!(88, region.y);
        assert_eq!(DIRTY_REGION_W, region.width);
        assert_eq!(DIRTY_REGION_H, region.height);
        assert_eq!(
            vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            region.data
        );

        // Assert dirty region in display manger is marked clean
        assert_eq!([0; MAX_DIRTY_ROWS], display_manager.dirty_regions);
    }

    fn draw_pixel(
        x: usize,
        y: usize,
        color: BinaryColor,
        display_manager: &mut DisplayManager<MockDevice, MockFrameBufferType>,
    ) {
        let point = Pixel(Point::new(x as i32, y as i32), color);
        let result = point.draw(display_manager);
        match result {
            Ok(_) => {}
            Err(_) => panic!("Draw ops failed"),
        }
    }

    fn draw_square(
        x: usize,
        y: usize,
        width: usize,
        color: BinaryColor,
        display_manager: &mut DisplayManager<MockDevice, MockFrameBufferType>,
    ) {
        let style = PrimitiveStyleBuilder::new().fill_color(color).build();
        let point = Point::new(x as i32, y as i32);
        let size = Size::new(width as u32, width as u32);
        let result = Rectangle::new(point, size)
            .into_styled(style)
            .draw(display_manager);
        match result {
            Ok(_) => {}
            Err(_) => panic!("Draw Square ops failed"),
        }
    }

    fn get_display_manager() -> DisplayManager<MockDevice, MockFrameBufferType> {
        let mock_framebuffer = MockFrameBuffer::<
            MOCK_DISPLAY_HEIGHT,
            MOCK_DISPLAY_WIDTH,
            MOCK_DISPLAY_BYTES,
            MOCK_DISPLAY_STRIDE,
        >::new();

        let mock_display_device = MockDevice::new();
        DisplayManager::new(mock_display_device, mock_framebuffer)
    }
    // MockFrameBuffer
    struct MockFrameBuffer<const H: usize, const W: usize, const BYTES: usize, const STRIDE: usize> {
        frame_data: [u8; BYTES],
        dirty_region_data: [u8; DIRTY_REGION_BYTES],
    }

    impl<const H: usize, const W: usize, const BYTES: usize, const STRIDE: usize>
        MockFrameBuffer<H, W, BYTES, STRIDE>
    {
        fn new() -> Self {
            Self {
                frame_data: [0; BYTES],
                dirty_region_data: [0; DIRTY_REGION_BYTES],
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

        fn set_pixel(&mut self, x: usize, y: usize, color: Self::Color) {
            let pixel_index = (STRIDE * y) + x / 8;
            let target_byte: &mut u8 = &mut self.frame_data[pixel_index];
            let target_bit = x % 8;
            let target_bit_value: u8 = if color.is_on() { 1 } else { 0 };
            let inverted_bit_mask: u8 = !(1 << target_bit);
            let bit_mask = target_bit_value << target_bit;
            // Clear target bit
            *target_byte &= inverted_bit_mask;
            // Set target set
            *target_byte |= bit_mask;
        }

        fn clear_frame_data(&mut self) {
            self.frame_data = [0; BYTES];
        }

        fn frame_data(&self) -> &[u8] {
            &self.frame_data
        }

        fn extract_region(&mut self, x: usize, y: usize) -> &[u8] {
            for i in 0..DIRTY_REGION_H {
                let index = (x / DIRTY_REGION_W) + (y + i) * STRIDE;
                self.dirty_region_data[i] = self.frame_data[index];
            }
            &self.dirty_region_data
        }

        fn dirty_region_buffer_size(&self) -> usize {
            DIRTY_REGION_BYTES
        }
    }

    struct MockDeviceArguments {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        data: Vec<u8>,
    }
    struct MockDevice {
        arguments: Vec<MockDeviceArguments>,
    }

    impl MockDevice {
        fn new() -> Self {
            Self { arguments: vec![] }
        }
    }

    impl Present for MockDevice {
        type PresentError = core::convert::Infallible;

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
            let argument = MockDeviceArguments {
                x: x as usize,
                y: y as usize,
                width: width as usize,
                height: height as usize,
                data: data.to_vec(),
            };
            self.arguments.push(argument);

            Ok(())
        }
    }
}
