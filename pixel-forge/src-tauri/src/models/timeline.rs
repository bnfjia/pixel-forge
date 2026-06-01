use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::asset::{Anchor, AssetType};

/// 混合模式 — serde rename ensures JSON matches frontend constants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    #[serde(rename = "Normal")]
    Normal,
    #[serde(rename = "Multiply")]
    Multiply,
    #[serde(rename = "Screen")]
    Screen,
    #[serde(rename = "Overlay")]
    Overlay,
}

/// 合成图层
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub id: Uuid,
    pub name: String,
    pub asset_type: AssetType,
    pub anchor: Anchor,
    pub blend_mode: BlendMode,
    pub offset_x: i32,
    pub offset_y: i32,
    pub opacity: f32,
    pub visible: bool,
    /// Per-frame visibility (if empty, use `visible` for all frames)
    #[serde(default)]
    pub visible_per_frame: Vec<bool>,
    /// Per-frame opacity (if empty, use `opacity` for all frames)
    #[serde(default)]
    pub opacity_per_frame: Vec<f32>,
}

impl Layer {
    pub fn new(name: String, asset_type: AssetType) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            asset_type,
            anchor: asset_type.default_anchor(),
            blend_mode: BlendMode::Normal,
            offset_x: 0,
            offset_y: 0,
            opacity: 1.0,
            visible: true,
            visible_per_frame: Vec::new(),
            opacity_per_frame: Vec::new(),
        }
    }

    /// Get visibility for a specific frame
    pub fn is_visible_at_frame(&self, frame_index: usize) -> bool {
        self.visible_per_frame
            .get(frame_index)
            .copied()
            .unwrap_or(self.visible)
    }

    /// Get opacity for a specific frame
    pub fn opacity_at_frame(&self, frame_index: usize) -> f32 {
        self.opacity_per_frame
            .get(frame_index)
            .copied()
            .unwrap_or(self.opacity)
    }
}

/// 时间线
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    pub layers: Vec<Layer>,
    pub total_frames: usize,
    pub frame_duration_ms: u32,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            layers: Vec::new(),
            total_frames: 12,
            frame_duration_ms: 100,
        }
    }
}

impl Timeline {
    pub fn new(total_frames: usize, frame_duration_ms: u32) -> Self {
        Self {
            layers: Vec::new(),
            total_frames,
            frame_duration_ms,
        }
    }

    pub fn add_layer(&mut self, layer: Layer) {
        self.layers.push(layer);
    }
}
