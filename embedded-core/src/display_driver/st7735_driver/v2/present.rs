use crate::{
    display::Present,
    display_driver::st7735_driver::{v2::St7735, Error},
};

use embedded_hal::digital::OutputPin;
use embedded_hal_async::{delay::DelayNs, spi::SpiDevice};

impl<SPI, DC, RST, D, const WIDTH: usize, const HEIGHT: usize> Present
    for St7735<SPI, DC, RST, D, WIDTH, HEIGHT>
where
    SPI: SpiDevice,
    DC: OutputPin,
    RST: OutputPin,
    D: DelayNs,
{
    type PresentError = Error<SPI::Error, DC::Error, RST::Error>;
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
        self.update_rect(x, y, width as usize, height as usize, data)
            .await
    }
}
