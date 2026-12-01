use std::error::Error;

use serde::de::DeserializeOwned;

use crate::log;

// missing file -> fail loudly at startup.
// check cross-references within the defs, validate fk ids

pub fn load_defs<T: DeserializeOwned>(path: &str) -> Result<T, Box<dyn Error>> {
    log!("load_defs: {}", path);
    let text = std::fs::read_to_string(String::from("data/defs/") + path)?;
    match toml::from_str(&text) {
        Ok(out) => {
            log!("Succeded");
            Ok(out)
        },
        Err(e) => Err(e.into())
    }
}
