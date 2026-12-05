use std::vec;

use serde::Deserialize;
use strum::{AsRefStr, Display, IntoStaticStr};

use crate::{model::{defs::ability::AbilityData, transient::cat::ability::AbilityActions::*}, phases::ability_actions::AbilityActions};

pub struct CatAbility {
    pub name: String,
    pub description: String,
    pub cd: u32,
    pub current_cd: u32,
    pub cost: u32,
    pub actions: Vec<AbilityActions>,
}

impl From<(String, AbilityData)> for CatAbility {
    fn from(value: (String, AbilityData)) -> Self {
        let (name, data) = value.to_owned();
        Self {
            name,
            description: data.desc,
            cd: data.cd,
            current_cd: 0,
            cost: data.cost,
            actions: vec![Blink(5)]
        }
    }
}

#[derive(Hash, Deserialize, Display, PartialEq, Eq, Clone, Copy, AsRefStr, IntoStaticStr)]
#[strum(serialize_all = "UPPERCASE")]
pub enum AbilityHotKey {
    Q,
    W,
    E,
}
