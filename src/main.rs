//! Soul Knight - 元气骑士风格的Roguelike游戏
//! 
//! 使用Bevy引擎构建的2D俯视角射击游戏

mod game;
mod player;
mod enemy;
mod weapon;
mod dungeon;
mod ui;
mod states;
mod resources;
mod components;
mod systems;
mod utils;

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use game::GamePlugin;
use states::GameState;

fn main() {
    let mut app = App::new();
    
    // Bevy默认插件
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Soul Knight".into(),
            resolution: (1280.0, 720.0).into(),
            resizable: true,
            ..default()
        }),
        ..default()
    }));
    
    // 物理引擎
    app.add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0));
    
    // Debug模式下添加物理调试渲染
    #[cfg(debug_assertions)]
    app.add_plugins(RapierDebugRenderPlugin::default());
    
    // 游戏状态
    app.init_state::<GameState>();
    
    // 游戏核心插件
    app.add_plugins(GamePlugin);
    
    app.run();
}
