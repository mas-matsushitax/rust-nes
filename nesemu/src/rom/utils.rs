use std::path::Path;

use crate::rom::Rom;

pub fn create_rom_from_file<P: AsRef<Path>>(path: P) -> Result<Rom, String> {
    let data = std::fs::read(path).map_err(|err| err.to_string())?;
    Rom::new(&data)
}
