//! 武器组件

use bevy::prelude::*;

/// 武器标记组件
#[derive(Component, Debug)]
pub struct Weapon;

/// 武器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
    /// 手枪
    Pistol,
    /// 步枪
    Rifle,
    /// 霰弹枪
    Shotgun,
    /// 冲锋枪
    SMG,
    /// 狙击枪
    Sniper,
    /// 激光枪
    Laser,
    /// 火箭筒
    RocketLauncher,
    /// 近战武器
    Melee,
    /// 弓箭
    Bow,
    /// 法杖
    Staff,
}

/// 武器属性
#[derive(Component, Debug, Clone)]
pub struct WeaponStats {
    /// 武器ID
    pub weapon_id: String,
    /// 武器名称
    pub weapon_name: String,
    /// 武器类型
    pub weapon_type: WeaponType,
    /// 基础伤害
    pub damage: f32,
    /// 射速（发/秒）
    pub fire_rate: f32,
    /// 弹匣容量
    pub magazine_size: u32,
    /// 当前弹药
    pub current_ammo: u32,
    /// 换弹时间
    pub reload_time: f32,
    /// 子弹速度
    pub bullet_speed: f32,
    /// 精准度（0-1，1为完全精准）
    pub accuracy: f32,
    /// 穿透数
    pub pierce: u32,
    /// 能量消耗
    pub energy_cost: f32,
    /// 暴击率加成
    pub crit_bonus: f32,
}

impl Default for WeaponStats {
    fn default() -> Self {
        Self {
            weapon_id: "pistol".to_string(),
            weapon_name: "手枪".to_string(),
            weapon_type: WeaponType::Pistol,
            damage: 3.0,
            fire_rate: 5.0,
            magazine_size: 10,
            current_ammo: 10,
            reload_time: 1.5,
            bullet_speed: 500.0,
            accuracy: 0.9,
            pierce: 0,
            energy_cost: 0.0,
            crit_bonus: 0.0,
        }
    }
}

/// 武器冷却组件
#[derive(Component, Debug)]
pub struct WeaponCooldown {
    pub timer: Timer,
    pub reloading: bool,
    pub reload_timer: Timer,
}

impl Default for WeaponCooldown {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.2, TimerMode::Once),
            reloading: false,
            reload_timer: Timer::from_seconds(1.5, TimerMode::Once),
        }
    }
}

/// 射击事件
#[derive(Event, Debug)]
pub struct ShootEvent {
    pub shooter: Entity,
    pub origin: Vec3,
    pub direction: Vec2,
    pub weapon_stats: WeaponStats,
    pub is_player: bool,
}

/// 预定义武器配置
pub struct WeaponPresets;

impl WeaponPresets {
    pub fn pistol() -> WeaponStats {
        WeaponStats {
            weapon_id: "pistol".to_string(),
            weapon_name: "手枪".to_string(),
            weapon_type: WeaponType::Pistol,
            damage: 3.0,
            fire_rate: 5.0,
            magazine_size: 10,
            current_ammo: 10,
            reload_time: 1.5,
            bullet_speed: 500.0,
            accuracy: 0.9,
            pierce: 0,
            energy_cost: 0.0,
            crit_bonus: 0.0,
        }
    }

    pub fn shotgun() -> WeaponStats {
        WeaponStats {
            weapon_id: "shotgun".to_string(),
            weapon_name: "霰弹枪".to_string(),
            weapon_type: WeaponType::Shotgun,
            damage: 2.0,
            fire_rate: 1.5,
            magazine_size: 6,
            current_ammo: 6,
            reload_time: 2.0,
            bullet_speed: 400.0,
            accuracy: 0.7,
            pierce: 0,
            energy_cost: 0.0,
            crit_bonus: 0.05,
        }
    }

    pub fn rifle() -> WeaponStats {
        WeaponStats {
            weapon_id: "rifle".to_string(),
            weapon_name: "步枪".to_string(),
            weapon_type: WeaponType::Rifle,
            damage: 4.0,
            fire_rate: 8.0,
            magazine_size: 30,
            current_ammo: 30,
            reload_time: 2.5,
            bullet_speed: 600.0,
            accuracy: 0.85,
            pierce: 1,
            energy_cost: 0.0,
            crit_bonus: 0.0,
        }
    }

    pub fn staff() -> WeaponStats {
        WeaponStats {
            weapon_id: "staff".to_string(),
            weapon_name: "法杖".to_string(),
            weapon_type: WeaponType::Staff,
            damage: 5.0,
            fire_rate: 3.0,
            magazine_size: 999,
            current_ammo: 999,
            reload_time: 0.0,
            bullet_speed: 350.0,
            accuracy: 1.0,
            pierce: 2,
            energy_cost: 10.0,
            crit_bonus: 0.1,
        }
    }
}
