/// Starts the program again. It is back in a moment with the stored patch, and the Daisy plays on
/// in the meantime.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    esp_hal::system::software_reset()
}
