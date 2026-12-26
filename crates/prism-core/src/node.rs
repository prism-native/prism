use std::sync::Arc;

use serde::{Deserialize, Serialize};
use taffy::NodeId;

use crate::style::{Color, DimensionValue, NodeStyle};

pub type ElementId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CanvasCmd {
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: String,
        #[serde(default)]
        radius: f32,
        #[serde(default)]
        border_color: Option<String>,
        #[serde(default)]
        border_width: f32,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        color: String,
        #[serde(default)]
        border_color: Option<String>,
        #[serde(default)]
        border_width: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        #[serde(default = "default_line_thickness")]
        thickness: f32,
        color: String,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        font_size: Option<f32>,
    },
}

fn default_line_thickness() -> f32 {
    2.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Box,
    Scroll,
    Text,
    Button,
    Input,
    Textarea,
    Checkbox,
    Switch,
    Slider,
    Progress,
    Divider,
    Badge,
    Image,
    Select,
    WebView,
    Canvas,
}

impl NodeKind {
    pub fn from_str_name(name: &str) -> Self {
        match name {
            "scroll" => Self::Scroll,
            "text" => Self::Text,
            "button" => Self::Button,
            "input" => Self::Input,
            "textarea" => Self::Textarea,
            "checkbox" => Self::Checkbox,
            "switch" => Self::Switch,
            "slider" => Self::Slider,
            "progress" => Self::Progress,
            "divider" => Self::Divider,
            "badge" => Self::Badge,
            "image" => Self::Image,
            "select" => Self::Select,
            "webview" => Self::WebView,
            "canvas" => Self::Canvas,
            _ => Self::Box,
        }
    }

    pub fn is_text_editable(self) -> bool {
        matches!(self, Self::Input | Self::Textarea)
    }

    pub fn is_default_clickable(self) -> bool {
        matches!(
            self,
            Self::Button
                | Self::Input
                | Self::Textarea
                | Self::Checkbox
                | Self::Switch
                | Self::Slider
                | Self::Select
                | Self::WebView
        )
    }

    pub fn is_focusable(self) -> bool {
        matches!(
            self,
            Self::Input
                | Self::Textarea
                | Self::Button
                | Self::Checkbox
                | Self::Switch
                | Self::Slider
                | Self::Select
                | Self::WebView
        )
    }

    pub fn apply_default_style(self, style: &mut NodeStyle) {
        match self {
            Self::Input => {
                style.height.get_or_insert(DimensionValue::Px(38.0));
                style.padding_x.get_or_insert(12.0);
                style
                    .background_color
                    .get_or_insert_with(|| "#0f172a".to_string());
                style
                    .border_color
                    .get_or_insert_with(|| "#334155".to_string());
                style.border_width.get_or_insert(1.0);
                style.border_radius.get_or_insert(8.0);
                style.font_size.get_or_insert(14.0);
            }
            Self::Textarea => {
                style.height.get_or_insert(DimensionValue::Px(110.0));
                style.padding.get_or_insert(10.0);
                style
                    .background_color
                    .get_or_insert_with(|| "#0f172a".to_string());
                style
                    .border_color
                    .get_or_insert_with(|| "#334155".to_string());
                style.border_width.get_or_insert(1.0);
                style.border_radius.get_or_insert(8.0);
                style.font_size.get_or_insert(14.0);
            }
            Self::Select => {
                style.height.get_or_insert(DimensionValue::Px(38.0));
                style.padding_x.get_or_insert(12.0);
                style
                    .background_color
                    .get_or_insert_with(|| "#0f172a".to_string());
                style
                    .hover_background_color
                    .get_or_insert_with(|| "#1e293b".to_string());
                style
                    .border_color
                    .get_or_insert_with(|| "#334155".to_string());
                style.border_width.get_or_insert(1.0);
                style.border_radius.get_or_insert(8.0);
                style.font_size.get_or_insert(14.0);
            }
            Self::Checkbox | Self::Switch => {
                style.height.get_or_insert(DimensionValue::Px(28.0));
                style.font_size.get_or_insert(14.0);
            }
            Self::Slider => {
                style.height.get_or_insert(DimensionValue::Px(28.0));
            }
            Self::Progress => {
                style.height.get_or_insert(DimensionValue::Px(10.0));
                style
                    .background_color
                    .get_or_insert_with(|| "#1e293b".to_string());
                style.border_radius.get_or_insert(999.0);
            }
            Self::Divider => {
                style.height.get_or_insert(DimensionValue::Px(1.0));
                style
                    .width
                    .get_or_insert(DimensionValue::Str("100%".to_string()));
                style
                    .background_color
                    .get_or_insert_with(|| "#1f2937".to_string());
            }
            Self::Badge => {
                style.height.get_or_insert(DimensionValue::Px(24.0));
                style.padding_x.get_or_insert(10.0);
                style
                    .background_color
                    .get_or_insert_with(|| "#1e293b".to_string());
                style.border_radius.get_or_insert(999.0);
                style.font_size.get_or_insert(12.0);
            }
            Self::Scroll => {
                style.overflow.get_or_insert_with(|| "scroll".to_string());
                // A scroll view used as a flex child must be allowed to shrink
                // to the available viewport instead of expanding to its content.
                style.min_height.get_or_insert(DimensionValue::Px(0.0));
            }
            Self::Image => {
                style.width.get_or_insert(DimensionValue::Px(120.0));
                style.height.get_or_insert(DimensionValue::Px(120.0));
                style.border_radius.get_or_insert(8.0);
            }
            Self::WebView => {
                style.min_height.get_or_insert(DimensionValue::Px(120.0));
                style
                    .background_color
                    .get_or_insert_with(|| "#0f172a".to_string());
                style
                    .border_color
                    .get_or_insert_with(|| "#334155".to_string());
                style.border_width.get_or_insert(1.0);
                style.border_radius.get_or_insert(10.0);
                style.padding.get_or_insert(16.0);
            }
            Self::Canvas => {
                style
                    .width
                    .get_or_insert(DimensionValue::Str("100%".to_string()));
                style.height.get_or_insert(DimensionValue::Px(160.0));
                style
                    .background_color
                    .get_or_insert_with(|| "#0f172a".to_string());
                style.border_radius.get_or_insert(8.0);
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct UiNode {
    pub id: ElementId,
    pub taffy_node: NodeId,
    pub kind: NodeKind,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub style: NodeStyle,
    pub children: Vec<ElementId>,
    pub clickable: bool,
    pub focusable: bool,
    pub checked: bool,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub secure: bool,
    pub caret_pos: usize,
    pub selection_anchor: Option<usize>,
    pub scroll_y: f32,
    pub content_height: f32,
    pub image_src: Option<String>,
    pub options: Arc<[String]>,
    pub selected_index: usize,
    pub dropdown_open: bool,
    pub aria_label: Option<String>,
    pub role: Option<String>,
    pub canvas_commands: Arc<[CanvasCmd]>,
}

#[derive(Debug, Clone)]
pub struct PaintItem {
    pub id: ElementId,
    pub kind: NodeKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub clip_rect: Option<[f32; 4]>,
    pub background: Color,
    pub gradient_to: Option<Color>,
    pub border_color: Color,
    pub border_width: f32,
    pub border_radius: f32,
    pub shadow_color: Color,
    pub shadow_blur: f32,
    pub shadow_offset_y: f32,
    pub opacity: f32,
    pub accent_color: Color,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub text_color: Color,
    pub placeholder_color: Color,
    pub font_size: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub center_text: bool,
    pub clickable: bool,
    pub focused: bool,
    pub keyboard_focused: bool,
    pub hovered: bool,
    pub checked: bool,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub secure: bool,
    pub caret_pos: usize,
    pub selection_range: Option<(usize, usize)>,
    pub scroll_y: f32,
    pub content_height: f32,
    pub image_src: Option<String>,
    pub object_fit: String,
    pub options: Arc<[String]>,
    pub selected_index: usize,
    pub dropdown_open: bool,
    pub aria_label: Option<String>,
    pub canvas_commands: Arc<[CanvasCmd]>,
}
