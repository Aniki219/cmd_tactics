# Definitions
missions
species

# Persistent Data
- player_cats
- player_missions
- player

# Persistent State
- PlayerCats
- Player

# App State
- Cat
- Stats
- Status
- Abilities

```mermaid
---
config:
  layout: elk
  look: handDrawn
  class:
      hideEmptyMembersBox: true
---
classDiagram
    direction BT

    namespace DefinitionsData {
        class abilities {
            name: string
            cd: i32
            cost: i32
            description: string
        }

        class missions {
            reward: mission.reward
            players: mission.players
            enemies: mission.enemies
        }
        
        class species {
            name: string
            health: string
            attack: string
            defense: string
            special: string
            resistance: string
            speed: string
            growth_rate: string
            abilities: species_abilities
        }

        class species.abilities {
            q: string,
            w: string,
            e: string,
        }

        class mission.reward {
            money: i32
            xp: i32
        }

        class mission.players {
            slot: i32
            pos: i32[]
        }

        class mission.enemies {
            name: string
            level: i32
            pos: i32[]
        }
    }

    namespace PersistentData {
        class player_cats {
            id: i32
            name: string
            xp: i32
            abilities: abilities
        }
        
        class player_cats.abilities {
            q: string,
            w: string,
            e: string,
        }
        class player_missions {}
        class player {}
    }

missions --> mission.reward
missions --> mission.players
missions --> mission.enemies

species --> species.abilities

player_cats --> player_cats.abilities


MissionData --> missions : load_defs
EnemySpawnData --> MissionData
PlayerSpawnData --> MissionData
MissionRewardData --> MissionData


namespace defs {
    class MissionData {
        pub name: String
        pub reward: MissionReward
        pub players: Vec<PlayerSpawn>
        pub enemies: Vec<EnemySpawn>
    }
    class MissionRewardData {
        pub money: i32
        pub xp: i32
    }
    class PlayerSpawnData {
        pub slot: usize
        pub pos: Coordinate
    }
    class EnemySpawnData {
        pub name: String
        pub level: i32
        pub pos: Coordinate
        pub abilities: Abilities
    }

    class SpeciesData {
        pub name: String
        pub health: Stat
        pub attack: Stat
        pub defense: Stat
        pub special: Stat
        pub resistance: Stat
        pub speed: Stat
        pub growth_rate: Stat
        pub abilities: Abilities
    }

    class AbilityData {
        name: string,
        cd: i32,
        cost: i32,
        description: string
    }
}

AbilityData --> abilities : load_def

namespace persistent {
    class PlayerCat {
        pub id: i32
        pub name: String
        pub xp: i32
        pub abilities: Map
    }
    class Player {

    }
    class MissionState {

    }
}

Player --> player
MissionState --> player_missions

namespace transient {
    class Cat {
        pub id: EntityId
        pub name: String
        pub level: i32
        health: i32
        max_health: i32
        attack: i32
        defense: i32
        special: i32
        resistance: i32
        speed: i32
        growth_rate: i32
        pub acted: bool

        pub abilities: Vec<CatAbility>

        pub status: Vec<Status>
    }
    class CatAbility {
        name: string,
        cd_cap: i32,
        cd: i32,
        cost: i32,
        description: i32,
    }

    class Status {
        StatBuff: (StatName i32 StatScale)
        Burn
        Mark
        Snare: i32
        Stun: i32
        Silence: i32
        Slow: i32
    }
}


PlayerCat --> player_cats : load_save

SpeciesData --> species : load_defs
Cat --> SpeciesData : spawn_mission
CatAbility --> PlayerCat : spawn_mission
Cat --> PlayerCat : spawn_mission
Cat --> PlayerSpawnData : spawn_mission
Cat --> EnemySpawnData : spawn_mission
CatAbility --> AbilityData : spawn_mission
CatAbility --> Cat

Status --> Cat
```