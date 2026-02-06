//! 游戏状态管理

use bevy::prelude::*;

/// 游戏主状态机
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub enum GameState {
    /// 加载资源
    #[default]
    Loading,
    /// 主菜单
    MainMenu,
    /// 角色选择
    CharacterSelect,
    /// 游戏中
    InGame,
    /// 暂停
    Paused,
    /// 游戏结束
    GameOver,
}

/// 游戏内子状态
#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, SubStates)]
#[source(GameState = GameState::InGame)]
pub enum InGameState {
    /// 探索房间
    #[default]
    Exploring,
    /// 战斗中
    Combat,
    /// 房间清理完成
    RoomCleared,
    /// Boss战
    BossFight,
}
