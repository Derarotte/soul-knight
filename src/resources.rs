//! 游戏资源定义

use bevy::prelude::*;
use std::collections::HashMap;

/// 游戏配置资源
#[derive(Resource, Debug)]
pub struct GameConfig {
    /// 基础难度倍率
    pub difficulty_multiplier: f32,
    /// 当前楼层
    pub current_floor: u32,
    /// 最大楼层
    pub max_floors: u32,
    /// 房间大小（格子数）
    pub room_size: UVec2,
    /// 每格子像素大小
    pub tile_size: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            difficulty_multiplier: 1.0,
            current_floor: 1,
            max_floors: 5,
            room_size: UVec2::new(15, 11),
            tile_size: 32.0,
        }
    }
}

/// 游戏统计数据
#[derive(Resource, Debug, Default)]
pub struct GameStats {
    /// 击杀敌人数
    pub enemies_killed: u32,
    /// 获得金币
    pub coins_collected: u32,
    /// 造成伤害
    pub damage_dealt: f32,
    /// 受到伤害
    pub damage_taken: f32,
    /// 已清理房间数
    pub rooms_cleared: u32,
    /// 游戏时间（秒）
    pub play_time: f32,
}

/// 玩家游戏存档数据
#[derive(Resource, Debug, Default)]
pub struct PlayerSaveData {
    /// 已解锁角色
    pub unlocked_characters: Vec<String>,
    /// 已解锁武器
    pub unlocked_weapons: Vec<String>,
    /// 总金币
    pub total_coins: u32,
    /// 最高楼层记录
    pub highest_floor: u32,
}

/// 精灵图集资源
#[derive(Resource, Debug, Default)]
pub struct SpriteAssets {
    pub player_atlas: Handle<TextureAtlasLayout>,
    pub enemy_atlas: Handle<TextureAtlasLayout>,
    pub weapon_atlas: Handle<TextureAtlasLayout>,
    pub tile_atlas: Handle<TextureAtlasLayout>,
    pub ui_atlas: Handle<TextureAtlasLayout>,
}

/// 音频资源
#[derive(Resource, Debug, Default)]
pub struct AudioAssets {
    pub sfx: HashMap<String, Handle<AudioSource>>,
    pub music: HashMap<String, Handle<AudioSource>>,
}

/// 当前房间数据
#[derive(Resource, Debug, Default)]
pub struct CurrentRoom {
    /// 房间ID
    pub id: u32,
    /// 是否已清理
    pub cleared: bool,
    /// 敌人数量
    pub enemy_count: u32,
    /// 房间类型
    pub room_type: RoomType,
}

/// 房间类型
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RoomType {
    #[default]
    Normal,
    Start,
    Boss,
    Treasure,
    Shop,
    Secret,
}

/// 输入缓冲资源
#[derive(Resource, Debug, Default)]
pub struct InputBuffer {
    pub movement: Vec2,
    pub aim_direction: Vec2,
    pub shoot_pressed: bool,
    pub skill_pressed: bool,
    pub interact_pressed: bool,
    pub dodge_pressed: bool,
}
