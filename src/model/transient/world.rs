use std::collections::HashMap;

use ratatui::style::Color;
use std::mem::discriminant;

use crate::{log, model::{common::{Coordinate, Layer}, defs::{ability::AbilityRegistry, mission::EnemySpawnData, species::SpeciesData}, persistent::player_cat::PlayerCat, transient::{cat::{Cat, ability::{AbilityHotKey, CatAbility}}, entity::{Entity, EntityId, EntityKind}}}, ui::renderable::Renderable, util::colors::CAT_COLORS, warn};


pub enum Side {
    Player,
    Enemy,
}

pub struct World {
    pub entities: HashMap<EntityId, Entity>,
    pub players: HashMap<EntityId, Cat>,
    pub enemies: HashMap<EntityId, Cat>,
    next_id: i32,
    pub grid: HashMap<Coordinate, Vec<Entity>>,
}

impl World {
    pub fn new() -> Self {
        log!("World created");
        Self {
            grid: HashMap::new(),
            entities: HashMap::new(),
            players: HashMap::new(),
            enemies: HashMap::new(),
            next_id: 1,
        }
    }
    pub fn spawn(
        &mut self,
        kind: EntityKind,
        pos: Coordinate,
        layer: Layer,
        color: Color,
    ) -> EntityId {
        let id = EntityId(self.get_next_id());
        let entity = Entity::new(id, kind, pos, color, layer);

        self.entities.insert(entity.id, entity);
        self.grid.entry(pos).or_default().push(entity);

        log!("Spawned {} id {}", kind, id);
        entity.id
    }

    pub fn spawn_player_cat(
        &mut self,
        pos: Coordinate,
        species: &SpeciesData,
        player_cat: &PlayerCat,
        ability_defs: &AbilityRegistry,
    ) {
        let n = self.players.len();
        let (kind, color) =
            (
                EntityKind::Cat(n as i32 + 1),
                CAT_COLORS[n % CAT_COLORS.len()],
            );

        let abilities: HashMap<AbilityHotKey, CatAbility> = player_cat
        .abilities
        .iter()
        .filter_map(|(k, v)| {
            let _key = k.as_ref().to_string();
            ability_defs
            .get(v.clone()).or_else(|| {
                warn!("No ability found named: {}", v);
                None
            })
            .cloned()
            .map(|a| (*k, CatAbility::from((v.clone(), a))))
        })
        .collect()
        ;

        let id = self.spawn(kind, pos, Layer::Entity, color);
        let level = player_cat.experience().level(&species.growth_rate);

        let cat = Cat::new(id, species, level, abilities);
        
        self.players.insert(id, cat);
    }

    pub fn spawn_enemy_cat(
        &mut self,
        pos: Coordinate,
        species: &SpeciesData,
        enemy_spawn: &EnemySpawnData,
        ability_defs: &AbilityRegistry,
    ) {
        let (kind, color) = (
                EntityKind::Enemy(self.enemies.len() as i32 + 1),
                Color::Red,
            );
        let id = self.spawn(kind, pos, Layer::Entity, color);

        let abilities = species
            .abilities
            .iter()
            .filter_map(|(k, _v)| {
                let key = k.as_ref().to_string();
                ability_defs
                    .get(key.clone())
                    .cloned()
                    .map(|a| (*k, CatAbility::from((key, a))))
            })
            .collect()
        ;

        let cat = Cat::new(id, species, enemy_spawn.level, abilities);

        self.enemies.insert(id, cat);
    }

    pub fn despawn(&mut self, id: EntityId) {
        let entity_pos = self.entities.get(&id).map(|e| e.pos);

        if let Some(pos) = entity_pos {
            if let Some(cell) = self.grid.get_mut(&pos) {
                cell.retain(|e| e.id != id);
            }
        }

        self.entities.remove(&id);
        self.players.remove(&id);
        self.enemies.remove(&id);
    }

    pub fn move_by(&mut self, id: EntityId, by: Coordinate) {
        // Update entity position
        let Some(entity) = self.entities.get_mut(&id) else {
            return;
        };
        let from = entity.pos;
        let to = Coordinate(from.0 + by.0, from.1 + by.1);

        self.move_to(id, to);
    }

    pub fn move_to(&mut self, id: EntityId, to: Coordinate) {
        let Some(entity) = self.entities.get_mut(&id) else {
            return;
        };
        let from = entity.pos;
        entity.prev_pos = from;
        entity.pos = to.clone();

        // Update grid position index
        if let Some(entities) = self.grid.get_mut(&from) {
            entities.retain(|e| e.id != id);
        }
        self.grid.entry(to).or_default().push(*entity);
    }

    pub fn revert_position(&mut self, id: EntityId) {
        let Some(entity) = self.entities.get(&id) else {
            return;
        };
        self.move_to(id, entity.prev_pos);
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn at(&self, pos: Coordinate) -> impl Iterator<Item = &Entity> {
        self.grid
            .get(&pos)
            .into_iter()
            .flatten()
            .filter_map(|e| self.entities.get(&e.id))
    }

    fn get_next_id(&mut self) -> i32 {
        let id = self.next_id;
        self.next_id += 1;

        return id;
    }

    pub fn renderable(&self, e: &Entity) -> Renderable {
        let mut r = Renderable::from(e);
        if self
            .players
            .get(&e.id)
            .or_else(|| self.enemies.get(&e.id))
            .is_some_and(|p| p.acted)
        {
            r.color = Color::Rgb(150, 150, 150);
        }
        r
    }

    pub fn get_first_player(&self) -> Option<&Entity> {
        self.players
            .iter()
            .min_by_key(|(_, p)| p.id)
            .and_then(|(_, p)| self.entities.get(&p.id))
    }

    pub fn cat_mut(&mut self, id: EntityId) -> Option<&mut Cat> {
        self.players
            .get_mut(&id)
            .or_else(|| self.enemies.get_mut(&id))
    }

    pub fn get_cat(&self, id: EntityId) -> Option<&Cat> {
        self.players.get(&id).or_else(|| self.enemies.get(&id))
    }

    pub fn cat_entity(&self, id: EntityId) -> (Option<&Cat>, Option<&Entity>) {
        (self.get_cat(id), self.get(id))
    }

    pub fn get_cats_in_range(&self, pos: Coordinate, kind: Option<EntityKind>) -> Vec<&Cat> {
        [
            Coordinate(1, 0),
            Coordinate(-1, 0),
            Coordinate(0, -1),
            Coordinate(0, 1),
        ]
        .iter()
        .map(|c| self.at(pos.plus(*c)))
        .flatten()
        .filter_map(|e| {
            if kind.is_none_or(|k| discriminant(&k) == discriminant(&e.kind)) {
                return Some(e.id);
            }
            None
        })
        .filter_map(|id| self.get_cat(id))
        .collect::<Vec<&Cat>>()
    }
}
