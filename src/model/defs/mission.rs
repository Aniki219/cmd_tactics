use serde::Deserialize;

use crate::model::{common::Coordinate, defs::ability::AbilityData, persistent::player_cat::Experience};

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct MissionRewardData {
    pub money: i32,
    pub xp: i32,
}

#[derive(Deserialize)]
pub struct PlayerSpawnData {
    pub slot: usize,
    pub pos: Coordinate,
}

#[derive(Deserialize)]
pub struct EnemySpawnData {
    pub name: String,
    pub level: i32,
    pub pos: Coordinate,
}

impl EnemySpawnData {
    pub fn experience(&self) -> Experience {
        Experience::Level(self.level)
    }
}

#[allow(dead_code)]
#[derive(Deserialize)]
pub struct MissionData {
    pub name: String,
    pub reward: MissionRewardData,
    pub players: Vec<PlayerSpawnData>,
    pub enemies: Vec<EnemySpawnData>,
}
