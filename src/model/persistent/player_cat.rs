use std::collections::HashMap;

use serde::Deserialize;

use crate::model::transient::{cat::{Cat, ability::AbilityHotKey}, stat::Stat};

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct PlayerCat {
    pub id: i32,
    pub name: String,
    pub xp: i32,
    pub abilities: HashMap<AbilityHotKey, String>
}

impl PlayerCat {
    pub fn experience(&self) -> Experience { Experience::Points(self.xp) }
}

pub enum Experience {
    Level(i32),
    Points(i32),
}

impl Experience {
    pub fn level(self, growth_rate: &Stat) -> i32 {
        match self {
            Experience::Level(l) => l,
            Experience::Points(xp) => Cat::xp_to_level(xp, growth_rate.value_at_level(0)),
        }
    }
}

#[derive(Deserialize, Default)]
pub struct PlayerCatRegistry { pub cats: HashMap<i32, PlayerCat> }

impl PlayerCatRegistry {
    pub fn get(&self, k: i32) -> Option<&PlayerCat> {
        self.cats.get(&k)
    }
}
