//! 地砖组件

use bevy::prelude::*;

/// 地砖标记组件
#[derive(Component, Debug)]
pub struct Tile;

/// 地砖类型
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileType {
    Floor,
    Wall,
    Door,
    Water,
    Lava,
    Pit,
}
