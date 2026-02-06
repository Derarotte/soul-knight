//! 工具模块

use bevy::prelude::*;
use rand::prelude::*;

/// 在范围内生成随机位置
pub fn random_position_in_range(min: Vec2, max: Vec2) -> Vec2 {
    let mut rng = rand::thread_rng();
    Vec2::new(
        rng.gen_range(min.x..max.x),
        rng.gen_range(min.y..max.y),
    )
}

/// 计算两点之间的方向向量
pub fn direction_to(from: Vec2, to: Vec2) -> Vec2 {
    (to - from).normalize_or_zero()
}

/// 将角度转换为方向向量
pub fn angle_to_direction(angle: f32) -> Vec2 {
    Vec2::new(angle.cos(), angle.sin())
}

/// 将方向向量转换为角度
pub fn direction_to_angle(direction: Vec2) -> f32 {
    direction.y.atan2(direction.x)
}

/// 线性插值
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// 平滑步进
pub fn smooth_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 随机方向
pub fn random_direction() -> Vec2 {
    let mut rng = rand::thread_rng();
    let angle = rng.gen_range(0.0..std::f32::consts::TAU);
    angle_to_direction(angle)
}

/// 在圆形区域内随机位置
pub fn random_in_circle(center: Vec2, radius: f32) -> Vec2 {
    let mut rng = rand::thread_rng();
    let angle = rng.gen_range(0.0..std::f32::consts::TAU);
    let distance = rng.gen_range(0.0..radius);
    center + angle_to_direction(angle) * distance
}

/// 检查点是否在矩形内
pub fn point_in_rect(point: Vec2, rect_center: Vec2, rect_half_size: Vec2) -> bool {
    let min = rect_center - rect_half_size;
    let max = rect_center + rect_half_size;
    point.x >= min.x && point.x <= max.x && point.y >= min.y && point.y <= max.y
}
