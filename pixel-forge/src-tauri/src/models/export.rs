use serde::{Serialize, Deserialize};

/// Export request from the frontend
#[derive(Serialize, Deserialize)]
pub struct ExportRequest {
    pub output_path: String,
    pub output_width: u32,
    pub output_height: u32,
    pub total_frames: usize,
    pub frame_duration_ms: u32,
    pub output_format: String,
    pub layers: Vec<LayerDef>,
}

/// Layer definition from the frontend
#[derive(Serialize, Deserialize)]
pub struct LayerDef {
    pub asset_path: String,
    pub sprite_paths: Vec<String>,
    pub visible: Vec<bool>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub opacity: Vec<f32>,
    pub anchor: String,
    pub frames: usize,
    pub asset_type: String,
    pub blend_mode: String,
}
