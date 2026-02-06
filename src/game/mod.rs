//! 游戏核心插件

mod setup;

use bevy::prelude::*;

use crate::player::PlayerPlugin;
use crate::enemy::EnemyPlugin;
use crate::weapon::WeaponPlugin;
use crate::dungeon::DungeonPlugin;
use crate::ui::UiPlugin;
use crate::systems::SystemsPlugin;
use crate::resources::*;
use crate::states::GameState;

/// 字体资源
#[derive(Resource, Debug)]
pub struct FontAssets {
    pub chinese_font: Handle<Font>,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // 初始化资源
            .init_resource::<GameConfig>()
            .init_resource::<GameStats>()
            .init_resource::<PlayerSaveData>()
            .init_resource::<SpriteAssets>()
            .init_resource::<AudioAssets>()
            .init_resource::<CurrentRoom>()
            .init_resource::<InputBuffer>()
            // 子插件
            .add_plugins((
                PlayerPlugin,
                EnemyPlugin,
                WeaponPlugin,
                DungeonPlugin,
                UiPlugin,
                SystemsPlugin,
            ))
            // 游戏启动设置
            .add_systems(Startup, (setup::setup_camera, setup::load_fonts))
            // 加载状态系统
            .add_systems(
                Update,
                setup::check_loading_complete.run_if(in_state(GameState::Loading)),
            );
    }
}
