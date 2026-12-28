use esp_bootloader_esp_idf::partitions::{FlashRegion, FlashStorage, read_partition_table};
use esp_hal::peripherals::FLASH;
use rack_graph::Patch;
use rack_panel::Memory;
use static_cell::StaticCell;

pub type PatchMemory = Memory<FlashRegion<'static, 'static>>;

/// The name in partitions.csv.
const NAME: &str = "patch";

static FLASH_CHIP: StaticCell<FlashStorage<'static>> = StaticCell::new();

/// Opens the place for the patch and reads it. Without the place the card still plays, but forgets.
pub fn open(flash: FLASH<'static>) -> (Option<PatchMemory>, Option<Patch>) {
    match find(flash) {
        Some(region) => {
            let (memory, patch) = Memory::open(region);
            (Some(memory), patch)
        }
        None => (None, None),
    }
}

fn find(flash: FLASH<'static>) -> Option<FlashRegion<'static, 'static>> {
    let flash = FLASH_CHIP.init(FlashStorage::new(flash, Default::default()).ok()?);
    let mut table = [0; 0xc00];
    let table = read_partition_table(flash, &mut table).ok()?;
    let place = table.iter().find(|place| place.label_as_str() == NAME)?;
    place.as_flash_region(flash).ok()
}
