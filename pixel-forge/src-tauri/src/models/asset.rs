use image::DynamicImage;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 素材类型（四层结构）— serde rename ensures JSON matches frontend constants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetType {
    #[serde(rename = "Background")]
    Background,
    #[serde(rename = "Text")]
    Text,
    #[serde(rename = "Element")]
    Element,
    #[serde(rename = "Effect")]
    Effect,
}

impl AssetType {
    pub fn name(&self) -> &'static str {
        match self {
            AssetType::Background => "背景",
            AssetType::Text => "文字",
            AssetType::Element => "元素",
            AssetType::Effect => "特效",
        }
    }

    pub fn default_anchor(&self) -> Anchor {
        match self {
            AssetType::Background => Anchor::TopLeft,
            AssetType::Text => Anchor::Center,
            AssetType::Element => Anchor::CenterBottom,
            AssetType::Effect => Anchor::Center,
        }
    }

    /// 是否需要去背景
    pub fn needs_transparency(&self) -> bool {
        match self {
            AssetType::Background => false,
            _ => true,
        }
    }
}

/// 锚点位置 — serde rename ensures JSON matches frontend constants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anchor {
    #[serde(rename = "TopLeft")]
    TopLeft,
    #[serde(rename = "TopCenter")]
    TopCenter,
    #[serde(rename = "Center")]
    Center,
    #[serde(rename = "CenterBottom")]
    CenterBottom,
}

/// 素材（包含不可序列化的图像数据）
#[derive(Debug, Clone)]
pub struct Asset {
    pub id: Uuid,
    pub name: String,
    pub asset_type: AssetType,
    pub frames: Vec<DynamicImage>,
}

impl Asset {
    pub fn new(name: String, asset_type: AssetType) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            asset_type,
            frames: Vec::new(),
        }
    }
}
