mod core;
mod models;
mod utils;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::core::{compositor, exporter, image_processor, prompt_generator};
use crate::core::prompt_generator::GeneratedPrompts;
use crate::models::asset::{Anchor, Asset, AssetType};
use crate::models::export::ExportRequest;
use crate::models::project::OutputFormat;
use crate::models::timeline::{BlendMode, Layer, Timeline};
use crate::utils::config::AppConfig;

// ============================================================
// 提示词生成
// ============================================================

#[tauri::command]
fn generate_prompts(
    model: String,
    event_context: String,
    issue_number: String,
    user_request: String,
) -> Result<GeneratedPrompts, String> {
    prompt_generator::generate_two_step(
        &model,
        &event_context,
        &issue_number,
        &user_request,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_prompts_template(
    event_context: String,
    issue_number: String,
) -> Result<GeneratedPrompts, String> {
    Ok(prompt_generator::generate_prompts_from_template(&event_context, &issue_number))
}

#[tauri::command]
fn decompose_scene(
    model: String,
    event_context: String,
    issue_number: String,
    user_request: String,
) -> Result<String, String> {
    prompt_generator::decompose_only(&model, &event_context, &issue_number, &user_request)
        .map_err(|e| e.to_string())
}

// ============================================================
// 素材管理
// ============================================================

#[derive(serde::Serialize)]
struct ImageInfo {
    width: u32,
    height: u32,
}

fn validate_input_path(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.is_absolute() {
        return Err("Path must be absolute".to_string());
    }
    if path.contains("..") {
        return Err("Path traversal (..) is not allowed".to_string());
    }
    let path_str = p.to_string_lossy().to_string();
    let blocked = [
        "/Windows", "\\Windows", "/Program Files", "\\Program Files",
        "/ProgramData", "\\ProgramData", "/System32", "\\System32",
        "/usr", "/bin", "/sbin", "/etc",
    ];
    for prefix in &blocked {
        if path_str.starts_with(prefix) {
            return Err(format!("Cannot access system directory: {}", prefix));
        }
    }
    Ok(())
}

fn validate_output_path(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.is_absolute() {
        return Err("Output path must be absolute".to_string());
    }
    let path_str = p.to_string_lossy().to_string();
    if path_str.contains("..") {
        return Err("Path traversal (..) is not allowed".to_string());
    }
    let blocked = [
        "/Windows", "\\Windows", "/Program Files", "\\Program Files",
        "/ProgramData", "\\ProgramData", "/System32", "\\System32",
        "/usr", "/bin", "/sbin", "/etc",
    ];
    for prefix in &blocked {
        if path_str.starts_with(prefix) {
            return Err(format!("Cannot write to system directory: {}", prefix));
        }
    }
    Ok(())
}

fn validate_output_dir(output_dir: &str) -> Result<(), String> {
    let path = std::path::Path::new(output_dir);
    if !path.is_absolute() {
        return Err("Output directory must be an absolute path".to_string());
    }
    let path_str = path.to_string_lossy().to_string();
    if path_str.contains("..") {
        return Err("Path traversal (..) is not allowed in output directory".to_string());
    }
    let blocked = [
        "/Windows", "\\Windows", "/Program Files", "\\Program Files",
        "/ProgramData", "\\ProgramData", "/System32", "\\System32",
        "/usr", "/bin", "/sbin", "/etc",
    ];
    for prefix in &blocked {
        if path_str.starts_with(prefix) {
            return Err(format!("Cannot write to system directory: {}", prefix));
        }
    }
    Ok(())
}

#[tauri::command]
fn get_image_info(path: String) -> Result<ImageInfo, String> {
    validate_input_path(&path)?;
    let img = image::open(&path).map_err(|e| format!("Failed to open: {}", e))?;
    Ok(ImageInfo {
        width: img.width(),
        height: img.height(),
    })
}

// ============================================================
// 图像处理
// ============================================================

fn parse_anchor(anchor_type: &str) -> Anchor {
    serde_json::from_value(serde_json::Value::String(anchor_type.to_string()))
        .unwrap_or(Anchor::Center)
}

#[tauri::command]
fn process_image(
    input_path: String,
    output_path: String,
    target_width: u32,
    target_height: u32,
    anchor_type: String,
    bg_threshold: u32,
    remove_bg: bool,
    do_crop: bool,
) -> Result<(), String> {
    validate_input_path(&input_path)?;
    validate_output_path(&output_path)?;
    let img = image::open(&input_path)
        .map_err(|e| format!("Failed to open: {}", e))?;

    let anchor = parse_anchor(&anchor_type);

    let processed = image_processor::process_asset_frame(
        &img, target_width, target_height, anchor, bg_threshold, remove_bg, do_crop,
    );

    processed.save(&output_path)
        .map_err(|e| format!("Failed to save: {}", e))?;

    Ok(())
}

#[derive(serde::Serialize)]
struct SpriteFrame {
    path: String,
    width: u32,
    height: u32,
}

#[tauri::command]
fn split_sprite_sheet(
    input_path: String,
    output_dir: String,
    cols: u32,
    rows: u32,
) -> Result<Vec<SpriteFrame>, String> {
    validate_input_path(&input_path)?;
    validate_output_dir(&output_dir)?;
    let img = image::open(&input_path)
        .map_err(|e| format!("Failed to open: {}", e))?;

    let cell_w = img.width() / cols;
    let cell_h = img.height() / rows;

    if cell_w == 0 || cell_h == 0 {
        return Err("Sprite sheet too small for given cols/rows".to_string());
    }

    std::fs::create_dir_all(&output_dir)
        .map_err(|e| format!("Failed to create output dir: {}", e))?;

    let mut frames = Vec::new();
    for row in 0..rows {
        for col in 0..cols {
            let x = col * cell_w;
            let y = row * cell_h;
            let frame = img.crop_imm(x, y, cell_w, cell_h);
            let filename = format!("frame_{:03}.png", row * cols + col);
            let out_path = std::path::Path::new(&output_dir).join(&filename);
            frame.save(&out_path)
                .map_err(|e| format!("Failed to save frame: {}", e))?;
            frames.push(SpriteFrame {
                path: out_path.to_string_lossy().to_string(),
                width: cell_w,
                height: cell_h,
            });
        }
    }

    Ok(frames)
}

// ============================================================
// 合成与导出
// ============================================================

fn parse_blend_mode(mode: &str) -> BlendMode {
    serde_json::from_value(serde_json::Value::String(mode.to_string()))
        .unwrap_or(BlendMode::Normal)
}

#[tauri::command]
fn export_animation(req: ExportRequest) -> Result<String, String> {
    validate_output_path(&req.output_path)?;

    let (canvas_w, canvas_h) = (req.output_width, req.output_height);
    let config = AppConfig::load();
    let bg_threshold = config.image_processing.background_threshold;

    let mut assets = HashMap::new();
    let mut timeline = Timeline::new(req.total_frames, req.frame_duration_ms);

    for (i, layer_def) in req.layers.iter().enumerate() {
        if !layer_def.asset_path.is_empty() {
            validate_input_path(&layer_def.asset_path)?;
        }
        for p in &layer_def.sprite_paths {
            if !p.is_empty() {
                validate_input_path(p)?;
            }
        }

        let asset_type: AssetType = serde_json::from_value(
            serde_json::Value::String(layer_def.asset_type.clone())
        ).unwrap_or(AssetType::Element);

        let anchor = parse_anchor(&layer_def.anchor);
        let needs_transparency = asset_type.needs_transparency();

        let raw_frames: Vec<image::DynamicImage> = if !layer_def.sprite_paths.is_empty() {
            let mut loaded = Vec::new();
            for p in &layer_def.sprite_paths {
                match image::open(p) {
                    Ok(img) => loaded.push(img),
                    Err(e) => return Err(format!("Failed to open sprite frame {}: {}", p, e)),
                }
            }
            loaded
        } else {
            match image::open(&layer_def.asset_path) {
                Ok(img) => vec![img],
                Err(e) => return Err(format!("Failed to open {}: {}", layer_def.asset_path, e)),
            }
        };

        if raw_frames.is_empty() {
            return Err(format!("No frames loaded for layer {}", i));
        }

        let processed_frames: Vec<image::DynamicImage> = raw_frames.iter().map(|img| {
            image_processor::process_asset_frame(
                img,
                canvas_w,
                canvas_h,
                anchor,
                bg_threshold,
                needs_transparency,
                needs_transparency,
            )
        }).collect();

        let mut asset = Asset::new(format!("layer_{}", i), asset_type);
        let asset_id = asset.id;
        asset.frames = processed_frames;
        assets.insert(asset_id, asset);

        let mut layer = Layer::new(
            format!("{}层", asset_type.name()),
            asset_type,
        );
        layer.anchor = anchor;
        layer.offset_x = layer_def.offset_x;
        layer.offset_y = layer_def.offset_y;
        layer.blend_mode = parse_blend_mode(&layer_def.blend_mode);
        layer.visible_per_frame = layer_def.visible.clone();
        layer.opacity_per_frame = layer_def.opacity.clone();
        timeline.add_layer(layer);
    }

    let frames = compositor::compose_all_frames(&timeline, &assets, canvas_w, canvas_h);
    if frames.is_empty() {
        return Err("No frames generated".to_string());
    }

    let format = if req.output_format == "APNG" {
        OutputFormat::Apng
    } else {
        OutputFormat::Gif
    };

    let path = PathBuf::from(&req.output_path);
    exporter::export(&frames, req.frame_duration_ms, &path, format)
        .map_err(|e| format!("Export failed: {}", e))?;

    Ok(path.to_string_lossy().to_string())
}

// ============================================================
// 配置
// ============================================================

#[tauri::command]
fn load_config() -> AppConfig {
    AppConfig::load()
}

#[tauri::command]
fn save_config(config: AppConfig) -> Result<(), String> {
    validate_config(&config)?;
    config.save().map_err(|e| e.to_string())
}

fn validate_config(config: &AppConfig) -> Result<(), String> {
    const ALLOWED_MODELS: &[&str] = &[
        "opencode/deepseek-v4-flash-free",
        "opencode/deepseek-v4",
        "opencode/gpt-4.1",
        "opencode/claude-sonnet-4",
    ];
    if !ALLOWED_MODELS.contains(&config.opencode.model.as_str()) {
        return Err(format!(
            "Invalid model '{}'. Allowed: {:?}",
            config.opencode.model, ALLOWED_MODELS
        ));
    }
    if config.output.default_width < 1 || config.output.default_width > 4096 {
        return Err("Width must be 1..4096".to_string());
    }
    if config.output.default_height < 1 || config.output.default_height > 4096 {
        return Err("Height must be 1..4096".to_string());
    }
    if config.output.default_frames < 1 || config.output.default_frames > 120 {
        return Err("Frames must be 1..120".to_string());
    }
    if config.output.default_frame_duration_ms < 16 {
        return Err("Frame duration must be >= 16ms".to_string());
    }
    Ok(())
}

// ============================================================
// 项目持久化
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProjectState {
    name: String,
    output_width: u32,
    output_height: u32,
    total_frames: usize,
    frame_duration_ms: u32,
    output_format: String,
    solar_term: String,
    issue_number: u32,
    opencode_model: String,
}

fn project_state_path() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "noosdaily", "pixel-animation-generator")
        .map(|dirs| dirs.data_dir().join("project.json"))
}

#[tauri::command]
fn save_project(state: ProjectState) -> Result<(), String> {
    let path = project_state_path().ok_or("Cannot determine project path")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_project() -> Result<ProjectState, String> {
    let path = project_state_path().ok_or("Cannot determine project path")?;
    if !path.exists() {
        return Err("No saved project".to_string());
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

// ============================================================
// App
// ============================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            generate_prompts,
            generate_prompts_template,
            decompose_scene,
            get_image_info,
            process_image,
            split_sprite_sheet,
            export_animation,
            load_config,
            save_config,
            save_project,
            load_project,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PixelForge");
}