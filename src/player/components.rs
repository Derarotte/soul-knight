//! 玩家专用组件

use bevy::prelude::*;

use crate::components::*;

/// 玩家标记组件
#[derive(Component, Debug)]
pub struct Player;

/// 玩家属性组件
#[derive(Component, Debug, Clone)]
pub struct PlayerStats {
    /// 角色ID
    pub character_id: String,
    /// 角色名称
    pub character_name: String,
    /// 技能冷却时间
    pub skill_cooldown: f32,
    /// 技能计时器
    pub skill_timer: Timer,
    /// 闪避冷却
    pub dodge_cooldown: f32,
    /// 闪避计时器
    pub dodge_timer: Timer,
    /// 是否在闪避中
    pub is_dodging: bool,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            character_id: "knight".to_string(),
            character_name: "骑士".to_string(),
            skill_cooldown: 8.0,
            skill_timer: Timer::from_seconds(0.0, TimerMode::Once),
            dodge_cooldown: 1.0,
            dodge_timer: Timer::from_seconds(0.0, TimerMode::Once),
            is_dodging: false,
        }
    }
}

/// 玩家控制器组件
#[derive(Component, Debug, Default)]
pub struct PlayerController {
    /// 移动输入
    pub move_input: Vec2,
    /// 瞄准方向
    pub aim_direction: Vec2,
    /// 是否正在射击
    pub shooting: bool,
    /// 是否按下技能键
    pub skill_pressed: bool,
}

/// 玩家武器槽组件
#[derive(Component, Debug)]
pub struct PlayerWeapons {
    /// 主武器
    pub primary: Option<Entity>,
    /// 副武器
    pub secondary: Option<Entity>,
    /// 当前使用的武器槽 (0=主武器, 1=副武器)
    pub current_slot: usize,
}

impl Default for PlayerWeapons {
    fn default() -> Self {
        Self {
            primary: None,
            secondary: None,
            current_slot: 0,
        }
    }
}

/// 玩家受伤事件
#[derive(Event, Debug)]
pub struct PlayerDamageEvent {
    pub damage: f32,
    pub source: DamageSource,
}

/// 玩家治疗事件
#[derive(Event, Debug)]
pub struct PlayerHealEvent {
    pub amount: f32,
}
