//! 武器模块

mod components;
mod systems;
mod bullet;

use bevy::prelude::*;

use crate::states::GameState;

pub use components::*;
pub use systems::*;
pub use bullet::*;

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_event::<ShootEvent>()
            .add_event::<BulletHitEvent>()
            .add_systems(
                Update,
                (
                    weapon_cooldown,
                    handle_shoot_events,
                    bullet_movement,
                    bullet_lifetime,
                )
                    .run_if(in_state(GameState::InGame)),
            );
    }
}
