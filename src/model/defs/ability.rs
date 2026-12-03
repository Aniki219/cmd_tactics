use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct AbilityData {
    pub cd: u32,
    pub cost: u32,
    pub desc: String,
}

#[derive(Deserialize, Default)]
pub struct AbilityRegistry {
    pub abilities: HashMap<String, AbilityData>,
}

impl AbilityRegistry {
    pub fn get(&self, k: String) -> Option<&AbilityData> {
        self.abilities.get(&k)
    }
}
