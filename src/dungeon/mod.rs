//! 地牢生成模块

mod generator;
mod room;
mod tile;

use bevy::prelude::*;

use crate::states::GameState;

pub use generator::*;
pub use room::*;
pub use tile::*;

pub struct DungeonPlugin;

impl Plugin for DungeonPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<DungeonData>()
            .add_systems(OnEnter(GameState::InGame), generate_dungeon)
            .add_systems(
                Update,
                (
                    check_room_cleared,
                    handle_room_transition,
                )
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(OnExit(GameState::InGame), cleanup_dungeon);
    }
}
