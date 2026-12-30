//! ViewRS 视觉主题调色板、通用常量与界面状态枚举。

use std::sync::Arc;
use std::time::Duration;

use crate::decoder::DecodedImage;
use crate::editor::CropRect;
use crate::settings::TransitionMode;

/// 返回指定切图过渡模式的动画时长（毫秒）。
pub(super) fn transition_duration_ms(mode: TransitionMode) -> f32 {
    match mode {
        TransitionMode::None => 0.0,
        TransitionMode::Fade => 220.0,
        TransitionMode::Slide => 260.0,
        TransitionMode::Zoom => 240.0,
    }
}

/// 切图过渡期间暂存的上一张图像快照（用于旧图滑出 / 交叉淡出）。
pub(super) struct TransitionPrev {
    pub(super) image: Arc<DecodedImage>,
    pub(super) draw_w: f32,
    pub(super) draw_h: f32,
    pub(super) pan_x: f32,
    pub(super) pan_y: f32,
    pub(super) frame_id_seed: usize,
}
/// 顶部一体化标题/工具栏高度（对齐 Windows 11 / macOS 系统标题栏）。
pub(super) const TOP_BAR_HEIGHT: f32 = 40.0;
/// 普通提示自动消失时长。
pub(super) const TOAST_INFO_DURATION: Duration = Duration::from_millis(2800);
/// 错误提示自动消失时长。
pub(super) const TOAST_ERROR_DURATION: Duration = Duration::from_millis(4500);

/// 视觉主题模式（Gemini 极简哑光双主题）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// 深色护眼画布（默认 `#131314`）。
    #[default]
    Dark,
    /// 浅色简洁画布（`#F8F9FA`）。
    Light,
}

#[derive(Clone, Copy)]
pub(super) struct ThemePalette {
    pub(super) canvas_bg: u32,
    pub(super) surface_bg: u32,
    pub(super) border_color: u32,
    pub(super) hover_bg: u32,
    pub(super) active_bg: u32,
    pub(super) text_primary: u32,
    pub(super) text_muted: u32,
    pub(super) accent: u32,
    pub(super) track_bg: u32,
    pub(super) checker_bg: u32,
}

impl ThemeMode {
    pub(super) fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette {
                canvas_bg: 0x131314,
                surface_bg: 0x1e1f20,
                border_color: 0x2f3133,
                hover_bg: 0x2b2d30,
                active_bg: 0x28354a,
                text_primary: 0xe3e3e3,
                text_muted: 0x9aa0a6,
                accent: 0x8ab4f8,
                track_bg: 0x2f3133,
                checker_bg: 0x232528,
            },
            Self::Light => ThemePalette {
                canvas_bg: 0xf8f9fa,
                surface_bg: 0xffffff,
                border_color: 0xdadce0,
                hover_bg: 0xf0f4f9,
                active_bg: 0xe8f0fe,
                text_primary: 0x1f1f1f,
                text_muted: 0x5f6368,
                accent: 0x1a73e8,
                track_bg: 0xdadce0,
                checker_bg: 0xe8eaed,
            },
        }
    }

    pub(super) fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// ViewRS 根视图状态。
#[derive(Clone, Copy, Debug)]
pub(super) enum CropDragMode {
    Draw {
        start_x: f32,
        start_y: f32,
    },
    Move {
        start_x: f32,
        start_y: f32,
        orig: CropRect,
    },
    Resize {
        start_x: f32,
        start_y: f32,
        orig: CropRect,
        left: bool,
        right: bool,
        top: bool,
        bottom: bool,
    },
    Pan {
        start_x: f32,
        start_y: f32,
        orig_pan_x: f32,
        orig_pan_y: f32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SettingsTab {
    #[default]
    Appearance,
    Browsing,
    Associations,
    Shortcuts,
    About,
}
