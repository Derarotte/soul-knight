//! 通用组件定义

use bevy::prelude::*;

/// 生命值组件
#[derive(Component, Debug, Clone)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn take_damage(&mut self, damage: f32) -> bool {
        self.current = (self.current - damage).max(0.0);
        self.current <= 0.0
    }

    pub fn heal(&mut self, amount: f32) {
        self.current = (self.current + amount).min(self.max);
    }

    pub fn percentage(&self) -> f32 {
        self.current / self.max
    }
}

/// 护甲组件
#[derive(Component, Debug, Clone)]
pub struct Armor {
    pub current: f32,
    pub max: f32,
}

impl Armor {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
}

/// 能量/魔力组件
#[derive(Component, Debug, Clone)]
pub struct Energy {
    pub current: f32,
    pub max: f32,
    pub regen_rate: f32,
}

impl Energy {
    pub fn new(max: f32, regen_rate: f32) -> Self {
        Self {
            current: max,
            max,
            regen_rate,
        }
    }
}

/// 移动速度组件
#[derive(Component, Debug, Clone)]
pub struct MovementSpeed(pub f32);

impl Default for MovementSpeed {
    fn default() -> Self {
        Self(200.0)
    }
}

/// 攻击力组件
#[derive(Component, Debug, Clone)]
pub struct Attack {
    pub damage: f32,
    pub crit_chance: f32,
    pub crit_multiplier: f32,
}

impl Attack {
    pub fn new(damage: f32) -> Self {
        Self {
            damage,
            crit_chance: 0.05,
            crit_multiplier: 2.0,
        }
    }
}

/// 碰撞层定义
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionLayer {
    Player = 1,
    Enemy = 2,
    PlayerBullet = 4,
    EnemyBullet = 8,
    Wall = 16,
    Pickup = 32,
}

/// 伤害来源标记
#[derive(Component, Debug, Clone, Copy)]
pub enum DamageSource {
    Player,
    Enemy,
    Environment,
}

/// 无敌帧组件
#[derive(Component, Debug)]
pub struct Invincibility {
    pub timer: Timer,
}

impl Invincibility {
    pub fn new(duration: f32) -> Self {
        Self {
            timer: Timer::from_seconds(duration, TimerMode::Once),
        }
    }
}

/// 动画状态组件
#[derive(Component, Debug, Clone)]
pub struct AnimationState {
    pub current_frame: usize,
    pub frame_count: usize,
    pub timer: Timer,
    pub looping: bool,
}

impl AnimationState {
    pub fn new(frame_count: usize, fps: f32, looping: bool) -> Self {
        Self {
            current_frame: 0,
            frame_count,
            timer: Timer::from_seconds(1.0 / fps, TimerMode::Repeating),
            looping,
        }
    }
}

/// 面向方向
#[derive(Component, Debug, Clone, Copy, Default)]
pub enum Facing {
    #[default]
    Right,
    Left,
    Up,
    Down,
}

/// 团队标记（用于区分敌我）
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Team {
    Player,
    Enemy,
    Neutral,
}
