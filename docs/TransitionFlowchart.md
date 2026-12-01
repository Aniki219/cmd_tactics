```mermaid
flowchart TD


    direction TB
    StartTurn ==> PlayerTurn
    StartTurn ==> EnemyTurn
    EndTurn <==> EnemyTurn
    EndTurn ==> StartTurn

subgraph Damage
    DealDamage --> DropLoot
    DropLoot ==> MissionComplete
end
    StartTurn <-->|status| DealDamage

subgraph PlayerTurnGroup [Player Turn]
    direction TB
    PlayerTurn <--> FieldMenu
    PlayerTurn <-->|cursor| PlayerSelected
    PlayerSelected <-->|cursor| ActionMenu
    

    ActionMenu ==>|cursor| PlayerTurn
    ActionMenu <-->|attack?| PlayerAttack
    
end


    direction TB


    FieldMenu ==> EndTurn

    DropLoot ==> ActionMenu
    
    PlayerAttack <-->|attack?| DealDamage

    EnemyTurn --> DealDamage
    EnemyTurn --> EndTurn
    

    PlayerTurn ==> EndTurn
   
```
