use crate::model::{
    defs::{
        ability::{AbilityRegistry}, load::load_defs, species::{SpeciesRegistry},
    }, persistent::{
        load::load_save, player_cat::{PlayerCatRegistry},
    },
};

#[derive(Default)]
pub struct GameData {
    pub species: SpeciesRegistry,
    pub player_cats: PlayerCatRegistry,
    pub ability_defs: AbilityRegistry,
}

impl GameData {
    pub fn load() -> Result<Self, String> {
        let species = load_defs::<SpeciesRegistry>("species.toml")
            .map_err(|e| format!("cats.toml: {e}"))?;
        let player_cats = load_save::<PlayerCatRegistry>("player_cats.toml") //Option<Cat>
            .map_err(|e| format!("player_cats.toml: {e}"))?
            .ok_or_else(|| "player_cats.toml missing".to_string())?;
        let ability_defs = load_defs::<AbilityRegistry>("abilities.toml")
            .map_err(|e| format!("abilities.toml: {e}"))?;
        Ok(Self {
            species,
            player_cats,
            ability_defs,
        })
    }
}
