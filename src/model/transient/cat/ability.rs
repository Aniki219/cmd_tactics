use serde::Deserialize;
use strum::{AsRefStr, Display, IntoStaticStr};

use crate::model::defs::ability::AbilityData;

pub struct CatAbility {
    pub name: String,
    pub description: String,
    pub cd: i32,
    pub current_cd: i32,
    pub cost: i32,
}

impl From<(String, AbilityData)> for CatAbility {
    fn from(value: (String, AbilityData)) -> Self {
        let (name, data) = value.to_owned();
        Self {
            name,
            description: data.desc,
            cd: data.cd,
            current_cd: data.cd,
            cost: data.cost,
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
