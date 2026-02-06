//! 敌人模块

mod components;
mod systems;
mod spawner;
mod ai;

use bevy::prelude::*;

use crate::states::{GameState, InGameState};

pub use components::*;
pub use systems::*;
pub use spawner::*;
pub use ai::*;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_event::<EnemyDeathEvent>()
            .add_event::<SpawnEnemyEvent>()
            .init_resource::<EnemySpawner>()
            .add_systems(
                Update,
                (
                    handle_spawn_events,
                    enemy_ai_update,
                    enemy_movement,
                    enemy_attack,
                    enemy_death_check,
                )
                    .chain()
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                OnEnter(InGameState::Combat),
                spawn_room_enemies,
            )
            .add_systems(OnExit(GameState::InGame), despawn_all_enemies);
    }
}
