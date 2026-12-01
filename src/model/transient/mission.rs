use crate::{log, model::{defs::{ability, mission::MissionData}, transient::{game::GameData, world::{Side, World}}}};


pub fn spawn_mission(
    world: &mut World,
    data: &GameData,
    mission: &MissionData,
    loadout: &[i32],
) -> Result<(), String> {
    let GameData {species, player_cats, ability_defs} = data.to_owned();
    for spawn in &mission.players {
        let cat_id = *loadout.get(spawn.slot - 1)
            .ok_or_else(|| format!("mission slot {} has no assigned cat", spawn.slot))?;
        let player_cat = player_cats.get(cat_id)
            .ok_or_else(|| format!("player_cats {} not found", cat_id))?;
        let species = species.get(&player_cat.name)
            .ok_or_else(|| format!("species {} not found in registry", &player_cat.name))?;
        world.spawn_player_cat(spawn.pos, species, &player_cat, &ability_defs);
    }
    for spawn in &mission.enemies {
        let Some(species) = species.get(&spawn.name) else {continue};
        world.spawn_enemy_cat(spawn.pos, species, spawn, &ability_defs);
    }
    Ok(())
}