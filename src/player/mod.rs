//! 玩家模块

mod components;
mod systems;

use bevy::prelude::*;

use crate::states::GameState;

pub use components::*;
pub use systems::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_event::<PlayerDamageEvent>()
            .add_event::<PlayerHealEvent>()
            .add_systems(OnEnter(GameState::InGame), spawn_player)
            .add_systems(
                Update,
                (
                    player_input,
                    player_movement,
                    player_aim,
                    player_invincibility,
                    player_animation,
                )
                    .chain()
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(OnExit(GameState::InGame), despawn_player);
    }
}
