// 定义时间结构与序列化类型
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Action {
    MouseMove { x: i32, y: i32},
    MouseDown { button: String, x: i32, y: i32},
    MouseUp { button: String, x: i32, y: i32},
    Wheel { delta_x: i32, delta_y: i32, x: i32, y: i32},
    KeyText { text: String },
}

// 记录鼠标和键盘事件用于回溯，存储在结构体中 迁移到sqlite数据库
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MouseEventRecord {
    pub timestamp_ms: u128,
    pub action: Action,
}