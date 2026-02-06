//! 敌人组件

use bevy::prelude::*;

/// 敌人标记组件
#[derive(Component, Debug)]
pub struct Enemy;

/// 敌人类型
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyType {
    /// 普通小兵
    Minion,
    /// 远程敌人
    Ranged,
    /// 近战敌人
    Melee,
    /// 精英怪
    Elite,
    /// Boss
    Boss,
}

/// 敌人AI状态
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EnemyAiState {
    #[default]
    Idle,
    Patrol,
    Chase,
    Attack,
    Flee,
    Stunned,
}

/// 敌人AI配置
#[derive(Component, Debug, Clone)]
pub struct EnemyAi {
    /// 检测玩家的范围
    pub detection_range: f32,
    /// 攻击范围
    pub attack_range: f32,
    /// 攻击冷却时间
    pub attack_cooldown: f32,
    /// 攻击计时器
    pub attack_timer: Timer,
    /// 当前目标
    pub target: Option<Entity>,
    /// 当前状态
    pub state: EnemyAiState,
}

impl Default for EnemyAi {
    fn default() -> Self {
        Self {
            detection_range: 300.0,
            attack_range: 50.0,
            attack_cooldown: 1.5,
            attack_timer: Timer::from_seconds(1.5, TimerMode::Once),
            target: None,
            state: EnemyAiState::Idle,
        }
    }
}

/// 敌人属性
#[derive(Component, Debug, Clone)]
pub struct EnemyStats {
    /// 敌人ID
    pub enemy_id: String,
    /// 敌人名称
    pub enemy_name: String,
    /// 掉落金币
    pub coin_drop: u32,
    /// 经验值
    pub exp_value: u32,
}

impl Default for EnemyStats {
    fn default() -> Self {
        Self {
            enemy_id: "goblin".to_string(),
            enemy_name: "哥布林".to_string(),
            coin_drop: 5,
            exp_value: 10,
        }
    }
}

/// 敌人死亡事件
#[derive(Event, Debug)]
pub struct EnemyDeathEvent {
    pub entity: Entity,
    pub position: Vec3,
    pub enemy_type: EnemyType,
    pub coin_drop: u32,
}

/// 生成敌人事件
#[derive(Event, Debug)]
pub struct SpawnEnemyEvent {
    pub enemy_type: EnemyType,
    pub position: Vec3,
}
