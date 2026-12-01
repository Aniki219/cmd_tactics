use serde::de::DeserializeOwned;

use crate::log;

pub fn load_save<T: DeserializeOwned>(path: &str) -> Result<Option<T>, Box<dyn std::error::Error>> {
    log!("Load save: {}", path);
    let text = std::fs::read_to_string(String::from("data/persistent/") + path)?;
    match toml::from_str(&text) {
        Ok(out) => {
            log!("Succeded");
            Ok(out)
        },
        Err(e) => Err(e.into())
    }
}

// write_save

// The main concern is not corrupting the save if the program dies mid-write.
// Write to a temp file, then rename, because rename is atomic on common filesystems:

// rust
// pub fn write_save(path: &Path, save: &SaveData) -> Result<(), SaveError> {
//     let text = toml::to_string_pretty(save)?;
//     if let Some(dir) = path.parent() {
//         fs::create_dir_all(dir)?;
//     }
//     let tmp = path.with_extension("toml.tmp");
//     fs::write(&tmp, text)?;
//     fs::rename(&tmp, path)?;
//     Ok(())
// }
