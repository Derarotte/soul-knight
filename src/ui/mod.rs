//! UI模块

mod hud;
mod menu;
mod components;

use bevy::prelude::*;

use crate::states::GameState;

pub use hud::*;
pub use menu::*;
pub use components::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            // 主菜单
            .add_systems(OnEnter(GameState::MainMenu), spawn_main_menu)
            .add_systems(
                Update,
                main_menu_interaction.run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(OnExit(GameState::MainMenu), cleanup_main_menu)
            // 游戏HUD
            .add_systems(OnEnter(GameState::InGame), spawn_hud)
            .add_systems(
                Update,
                (update_health_bar, update_energy_bar, update_ammo_display)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(OnExit(GameState::InGame), cleanup_hud)
            // 暂停菜单
            .add_systems(OnEnter(GameState::Paused), spawn_pause_menu)
            .add_systems(
                Update,
                pause_menu_interaction.run_if(in_state(GameState::Paused)),
            )
            .add_systems(OnExit(GameState::Paused), cleanup_pause_menu)
            // 暂停按键检测
            .add_systems(
                Update,
                toggle_pause.run_if(in_state(GameState::InGame).or(in_state(GameState::Paused))),
            );
    }
}

/// 切换暂停
fn toggle_pause(
    keyboard: Res<ButtonInput<KeyCode>>,
    current_state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        match current_state.get() {
            GameState::InGame => next_state.set(GameState::Paused),
            GameState::Paused => next_state.set(GameState::InGame),
            _ => {}
        }
    }
}
