//! 公共系统模块

mod camera;
mod collision;
mod damage;

use bevy::prelude::*;

use crate::states::GameState;

pub use camera::*;
pub use collision::*;
pub use damage::*;

pub struct SystemsPlugin;

impl Plugin for SystemsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_event::<DamageEvent>()
            .add_systems(
                Update,
                (
                    camera_follow_player,
                    handle_collision_events,
                    check_contact_damage,
                    handle_damage_events,
                    update_game_time,
                )
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

/// 更新游戏时间
fn update_game_time(time: Res<Time>, mut game_stats: ResMut<crate::resources::GameStats>) {
    game_stats.play_time += time.delta_secs();
}
