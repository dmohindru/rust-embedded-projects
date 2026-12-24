pub mod manager;

/// Async presentation of the framebuffer.
///
/// Futures are intentionally not required to implement `Send`,
/// as this crate targets `no_std` embedded environments where
/// executors are typically single-threaded.
#[allow(async_fn_in_trait)]
pub trait Present {
    type PresentError;

    async fn present(&mut self) -> Result<(), Self::PresentError>;

    async fn update_rect(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        data: &[u8],
    ) -> Result<(), Self::PresentError>;
}
