//! 房间组件

use bevy::prelude::*;

/// 房间标记组件
#[derive(Component, Debug)]
pub struct Room;

/// 房间门组件
#[derive(Component, Debug)]
pub struct Door {
    pub direction: super::generator::Direction,
    pub leads_to: u32,
    pub locked: bool,
}
