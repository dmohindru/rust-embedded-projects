use crate::display_driver::frame_buffer::PixelLayout;
pub struct Ssd1306PixelLayout;

impl PixelLayout for Ssd1306PixelLayout {
    fn write_pixel(framebuffer: &mut [u8], width: usize, x: usize, y: usize, encoded: u32) {
        let page_size: usize = 8;
        let page_num = y / page_size;
        let byte_num = page_num * width + x;
        let bit_num = y % page_size;
        let mut byte = framebuffer[byte_num];
        let mask = 1 << bit_num;
        byte &= !mask;
        byte = byte | (0x01 & (encoded as u8)) << bit_num;
        framebuffer[byte_num] = byte;
    }

    fn read_pixel(_framebuffer: &[u8], _width: usize, _x: usize, _y: usize) -> u32 {
        todo!()
    }

    fn extract_region(
        framebuffer: &[u8],
        region_buffer: &mut [u8],
        width: usize,
        x: usize,
        y: usize,
        region_width: usize,
        _region_height: usize,
    ) -> usize {
        let page_size: usize = 8;
        let total_pages_to_read = region_width / page_size;
        let mut region_byte_counter: usize = 0;
        for j in y..y + total_pages_to_read {
            let page_num = j / page_size;
            for i in x..x + region_width {
                let byte_num = page_num * width + i;
                region_buffer[region_byte_counter] = framebuffer[byte_num];
                region_byte_counter += 1;
            }
        }
        region_byte_counter
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_write_pixel_data_to_right_memory_location() {
        let mut framebuffer: [u8; 1024] = [0; 1024];
        let width = 128;
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 0, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 2, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 4, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 6, 1);
        let byte = framebuffer[0];
        assert_eq!(0x55, byte);

        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 57, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 59, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 61, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 63, 1);
        let byte = framebuffer[1023];
        assert_eq!(0xAA, byte);

        // Check random buffer locations
        assert_eq!(0x00, framebuffer[1]);
        assert_eq!(0x00, framebuffer[1022]);
        assert_eq!(0x00, framebuffer[100]);
    }

    #[test]
    fn should_clear_pixel_data_to_right_memory_location() {
        let mut framebuffer: [u8; 1024] = [0; 1024];
        let width = 128;
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 0, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 2, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 4, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 6, 1);
        // Clear pixels
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 0, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 2, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 4, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 0, 6, 0);
        let byte = framebuffer[0];
        assert_eq!(0x00, byte);

        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 57, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 59, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 61, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 63, 1);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 57, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 59, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 61, 0);
        Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, 127, 63, 0);
        let byte = framebuffer[1023];
        assert_eq!(0x00, byte);

        // Check random locations
        assert_eq!(0x00, framebuffer[1]);
        assert_eq!(0x00, framebuffer[1022]);
        assert_eq!(0x00, framebuffer[100]);
    }

    #[test]
    fn should_extract_region_and_return_extracted_num_of_bytes() {
        const REGION_BYTES: usize = 8;
        let mut framebuffer: [u8; 1024] = [0; 1024];
        let mut region_buffer: [u8; REGION_BYTES] = [0; REGION_BYTES];
        let width = 128;
        let region_size: usize = 8;

        let mut encoded_value: u32 = 0;

        /*
        This block will generate a grid of 8x8 as
        0 1 0 1 0 1 0 1
        1 0 1 0 1 0 1 0
        0 1 0 1 0 1 0 1
        1 0 1 0 1 0 1 0
        0 1 0 1 0 1 0 1
        1 0 1 0 1 0 1 0
        0 1 0 1 0 1 0 1
        1 0 1 0 1 0 1 0
        */
        let x: usize = 0;
        let y: usize = 0;
        for j in y..y + region_size {
            for i in x..x + region_size {
                Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, i, j, encoded_value);
                encoded_value = !encoded_value;
            }
            encoded_value = !encoded_value;
        }

        let x: usize = 120;
        let y: usize = 56;
        for j in y..y + region_size {
            for i in x..x + region_size {
                Ssd1306PixelLayout::write_pixel(&mut framebuffer, width, i, j, encoded_value);
                encoded_value = !encoded_value;
            }
            encoded_value = !encoded_value;
        }

        let expected_region_buffer: [u8; REGION_BYTES] =
            [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];

        assert_eq!(
            REGION_BYTES,
            Ssd1306PixelLayout::extract_region(
                &framebuffer,
                &mut region_buffer,
                width,
                0,
                0,
                region_size,
                region_size
            )
        );
        assert_eq!(expected_region_buffer, region_buffer);
        region_buffer = [0; REGION_BYTES];

        assert_eq!(
            REGION_BYTES,
            Ssd1306PixelLayout::extract_region(
                &framebuffer,
                &mut region_buffer,
                width,
                120,
                56,
                region_size,
                region_size
            )
        );
        assert_eq!(expected_region_buffer, region_buffer);
    }
}
