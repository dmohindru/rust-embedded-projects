use crate::display_driver::frame_buffer::PixelLayout;

pub struct Rgb565PixelLayout;

impl PixelLayout for Rgb565PixelLayout {
    fn write_pixel(framebuffer: &mut [u8], width: usize, x: usize, y: usize, encoded: u32) {
        assert!(
            x < width,
            "Invalid coordinates, supplied x coordinate don't align with width param"
        );
        let bytes_per_pixel: usize = 2;
        let offset = (width * y + x) * bytes_per_pixel;
        let high_byte: u8 = (encoded >> 8) as u8 & 0xFF;
        let low_byte: u8 = encoded as u8 & 0xFF;
        framebuffer[offset] = high_byte;
        framebuffer[offset + 1] = low_byte;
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
        region_height: usize,
    ) -> usize {
        let bytes_per_pixel: usize = 2;
        let mut region_byte_counter: usize = 0;
        for j in y..y + region_height {
            for i in x..x + region_width {
                let offset = (width * j + i) * bytes_per_pixel;
                region_buffer[region_byte_counter] = framebuffer[offset];
                region_byte_counter += 1;
                region_buffer[region_byte_counter] = framebuffer[offset + 1];
                region_byte_counter += 1;
            }
        }
        region_byte_counter
    }
}

#[cfg(test)]
mod tests {

    use crate::display_driver::frame_buffer::{pixel_layout::Rgb565PixelLayout, PixelLayout};

    #[test]
    fn should_write_pixel_data_to_write_memory_location() {
        let width = 128;
        // let height = 64;
        // buffer size = 128 X 64 X 2 = 16384
        let mut framebuffer: [u8; 16384] = [0; 16384];
        let encoded_color: u32 = 0b11100_110111_00111;
        // Coordinates (0, 0)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 0, 0, encoded_color);
        assert_eq!(0b1110_0110, framebuffer[0]);
        assert_eq!(0b1110_0111, framebuffer[1]);

        // Coordinates (127, 0)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 127, 0, encoded_color);
        let offset: usize = 127 * 2;
        assert_eq!(0b1110_0110, framebuffer[offset]);
        assert_eq!(0b1110_0111, framebuffer[offset + 1]);

        // Coordinate (0, 1)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 0, 1, encoded_color);
        let offset: usize = (128 * 1 + 0) * 2;
        assert_eq!(0b1110_0110, framebuffer[offset]);
        assert_eq!(0b1110_0111, framebuffer[offset + 1]);

        // Coordinate (127, 63)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 127, 63, encoded_color);
        let offset: usize = (128 * 63 + 127) * 2;
        assert_eq!(0b1110_0110, framebuffer[offset]);
        assert_eq!(0b1110_0111, framebuffer[offset + 1]);

        // Coordinate (0, 63)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 0, 63, encoded_color);
        let offset: usize = (128 * 63 + 0) * 2;
        assert_eq!(0b1110_0110, framebuffer[offset]);
        assert_eq!(0b1110_0111, framebuffer[offset + 1]);

        // Coordinates (30, 30)
        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 30, 20, encoded_color);
        let offset: usize = (128 * 20 + 30) * 2;
        assert_eq!(0b1110_0110, framebuffer[offset]);
        assert_eq!(0b1110_0111, framebuffer[offset + 1]);
    }

    #[test]
    #[should_panic(
        expected = "Invalid coordinates, supplied x coordinate don't align with width param"
    )]
    fn should_panic_if_coordinates_do_not_align_with_supplied_width_param() {
        let width = 128;
        // let height = 64;
        // buffer size = 128 X 64 X 2 = 16384
        let mut framebuffer: [u8; 16384] = [0; 16384];
        let encoded_color: u32 = 0b11111_000111_000111;

        Rgb565PixelLayout::write_pixel(&mut framebuffer, width, 128, 0, encoded_color);
    }

    #[test]
    fn should_extract_region_and_return_extracted_num_of_bytes() {
        const REGION_BUFFER_SIZE: usize = 128;
        let width = 128;
        // let height = 64;
        // buffer size = 128 X 64 X 2 = 16384
        let mut framebuffer: [u8; 16384] = [0; 16384];
        let mut region_buffer: [u8; REGION_BUFFER_SIZE] = [0; 128];
        let encoded_color_one: u32 = 0b11100_110111_00111;
        let encoded_color_two: u32 = 0b00000_111111_00000;
        let region_size: usize = 8;
        let x: usize = 0;
        let y: usize = 0;
        for j in y..y + region_size {
            for i in x..x + region_size {
                if i % 2 == 0 {
                    Rgb565PixelLayout::write_pixel(
                        &mut framebuffer,
                        width,
                        i,
                        j,
                        encoded_color_one,
                    );
                } else {
                    Rgb565PixelLayout::write_pixel(
                        &mut framebuffer,
                        width,
                        i,
                        j,
                        encoded_color_two,
                    );
                }
            }
        }

        // Set region pixels
        let x: usize = 120;
        let y: usize = 56;
        for j in y..y + region_size {
            for i in x..x + region_size {
                if i % 2 == 0 {
                    Rgb565PixelLayout::write_pixel(
                        &mut framebuffer,
                        width,
                        i,
                        j,
                        encoded_color_one,
                    );
                } else {
                    Rgb565PixelLayout::write_pixel(
                        &mut framebuffer,
                        width,
                        i,
                        j,
                        encoded_color_two,
                    );
                }
            }
        }

        let mut expected_region_buffer: [u8; REGION_BUFFER_SIZE] = [0; REGION_BUFFER_SIZE];
        for i in (0..REGION_BUFFER_SIZE).step_by(4) {
            let color_one_bytes = encoded_color_one.to_le_bytes();
            let color_two_bytes = encoded_color_two.to_le_bytes();
            expected_region_buffer[i + 0] = color_one_bytes[1];
            expected_region_buffer[i + 1] = color_one_bytes[0];
            expected_region_buffer[i + 2] = color_two_bytes[1];
            expected_region_buffer[i + 3] = color_two_bytes[0];
        }

        let num_bytes = Rgb565PixelLayout::extract_region(
            &framebuffer,
            &mut region_buffer,
            width,
            0,
            0,
            region_size,
            region_size,
        );

        assert_eq!(REGION_BUFFER_SIZE, num_bytes);
        assert_eq!(expected_region_buffer, region_buffer);
        region_buffer = [0; REGION_BUFFER_SIZE];

        let num_bytes = Rgb565PixelLayout::extract_region(
            &framebuffer,
            &mut region_buffer,
            width,
            120,
            56,
            region_size,
            region_size,
        );

        assert_eq!(REGION_BUFFER_SIZE, num_bytes);
        assert_eq!(expected_region_buffer, region_buffer);
    }
}
