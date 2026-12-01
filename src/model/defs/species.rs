use std::collections::HashMap;

use serde::Deserialize;

use crate::model::transient::{cat::ability::AbilityHotKey, stat::Stat};

#[derive(Deserialize, Clone)]
pub struct SpeciesData {
    pub name: String,
    pub health: Stat,
    pub attack: Stat,
    pub defense: Stat,
    pub special: Stat,
    pub resistance: Stat,
    pub speed: Stat,
    pub growth_rate: Stat,
    pub abilities: HashMap<AbilityHotKey, String>
}

#[derive(Deserialize, Default)]
pub struct SpeciesRegistry {
    pub species: HashMap<String, SpeciesData>,
}

impl SpeciesRegistry {
    pub fn get(&self, k: &String) -> Option<&SpeciesData> {
        self.species.get(k)
    }
}
