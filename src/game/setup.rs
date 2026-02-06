//! 游戏初始化设置

use bevy::prelude::*;

use crate::states::GameState;
use super::FontAssets;

/// 设置2D相机
pub fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.1, 0.1, 0.15)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1000.0),
    ));
    
    info!("Camera initialized");
}

/// 加载字体
pub fn load_fonts(mut commands: Commands, asset_server: Res<AssetServer>) {
    let chinese_font = asset_server.load("fonts/msyh.ttc");
    commands.insert_resource(FontAssets { chinese_font });
    info!("Fonts loading...");
}

/// 检查资源加载完成
pub fn check_loading_complete(
    mut next_state: ResMut<NextState<GameState>>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
) {
    // 简单的加载检测，后续可以改为真正的资源加载检测
    *elapsed += time.delta_secs();
    
    if *elapsed > 0.5 {
        info!("Loading complete, transitioning to MainMenu");
        next_state.set(GameState::MainMenu);
    }
}
