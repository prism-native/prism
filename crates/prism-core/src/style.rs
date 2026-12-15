use serde::{Deserialize, Serialize};
use taffy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().trim_start_matches('#');
        match s.len() {
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                Some(Self {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: 1.0,
                })
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                let a = u8::from_str_radix(&s[6..8], 16).ok()?;
                Some(Self {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: a as f32 / 255.0,
                })
            }
            _ => None,
        }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn to_rgba_u8(self) -> [u8; 4] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0) as u8,
            (self.g.clamp(0.0, 1.0) * 255.0) as u8,
            (self.b.clamp(0.0, 1.0) * 255.0) as u8,
            (self.a.clamp(0.0, 1.0) * 255.0) as u8,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DimensionValue {
    Px(f32),
    Str(String),
}

impl DimensionValue {
    pub fn to_taffy(&self) -> Dimension {
        match self {
            DimensionValue::Px(v) => Dimension::Length(*v),
            DimensionValue::Str(s) => {
                let trimmed = s.trim();
                if trimmed == "auto" {
                    Dimension::Auto
                } else if let Some(pct) = trimmed.strip_suffix('%') {
                    pct.parse::<f32>()
                        .map(|v| Dimension::Percent(v / 100.0))
                        .unwrap_or(Dimension::Auto)
                } else if let Some(px) = trimmed.strip_suffix("px") {
                    px.parse::<f32>()
                        .map(Dimension::Length)
                        .unwrap_or(Dimension::Auto)
                } else {
                    trimmed
                        .parse::<f32>()
                        .map(Dimension::Length)
                        .unwrap_or(Dimension::Auto)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeStyle {
    pub flex_direction: Option<String>,
    pub align_items: Option<String>,
    pub justify_content: Option<String>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub padding_x: Option<f32>,
    pub padding_y: Option<f32>,
    pub width: Option<DimensionValue>,
    pub height: Option<DimensionValue>,
    pub min_width: Option<DimensionValue>,
    pub min_height: Option<DimensionValue>,
    pub background_color: Option<String>,
    pub hover_background_color: Option<String>,
    pub border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: Option<f32>,
    pub color: Option<String>,
    pub font_size: Option<f32>,
}

impl NodeStyle {
    pub fn merge_from(&mut self, other: NodeStyle) {
        if other.flex_direction.is_some() {
            self.flex_direction = other.flex_direction;
        }
        if other.align_items.is_some() {
            self.align_items = other.align_items;
        }
        if other.justify_content.is_some() {
            self.justify_content = other.justify_content;
        }
        if other.flex_grow.is_some() {
            self.flex_grow = other.flex_grow;
        }
        if other.flex_shrink.is_some() {
            self.flex_shrink = other.flex_shrink;
        }
        if other.gap.is_some() {
            self.gap = other.gap;
        }
        if other.padding.is_some() {
            self.padding = other.padding;
        }
        if other.padding_x.is_some() {
            self.padding_x = other.padding_x;
        }
        if other.padding_y.is_some() {
            self.padding_y = other.padding_y;
        }
        if other.width.is_some() {
            self.width = other.width;
        }
        if other.height.is_some() {
            self.height = other.height;
        }
        if other.min_width.is_some() {
            self.min_width = other.min_width;
        }
        if other.min_height.is_some() {
            self.min_height = other.min_height;
        }
        if other.background_color.is_some() {
            self.background_color = other.background_color;
        }
        if other.hover_background_color.is_some() {
            self.hover_background_color = other.hover_background_color;
        }
        if other.border_color.is_some() {
            self.border_color = other.border_color;
        }
        if other.border_width.is_some() {
            self.border_width = other.border_width;
        }
        if other.border_radius.is_some() {
            self.border_radius = other.border_radius;
        }
        if other.color.is_some() {
            self.color = other.color;
        }
        if other.font_size.is_some() {
            self.font_size = other.font_size;
        }
    }

    pub fn to_taffy_style(&self) -> Style {
        let mut style = Style {
            display: Display::Flex,
            flex_direction: match self.flex_direction.as_deref() {
                Some("row") => FlexDirection::Row,
                Some("row-reverse") => FlexDirection::RowReverse,
                Some("column-reverse") => FlexDirection::ColumnReverse,
                _ => FlexDirection::Column,
            },
            align_items: match self.align_items.as_deref() {
                Some("start") | Some("flex-start") => Some(AlignItems::FlexStart),
                Some("center") => Some(AlignItems::Center),
                Some("end") | Some("flex-end") => Some(AlignItems::FlexEnd),
                Some("stretch") => Some(AlignItems::Stretch),
                _ => None,
            },
            justify_content: match self.justify_content.as_deref() {
                Some("start") | Some("flex-start") => Some(JustifyContent::FlexStart),
                Some("center") => Some(JustifyContent::Center),
                Some("end") | Some("flex-end") => Some(JustifyContent::FlexEnd),
                Some("space-between") => Some(JustifyContent::SpaceBetween),
                Some("space-around") => Some(JustifyContent::SpaceAround),
                Some("space-evenly") => Some(JustifyContent::SpaceEvenly),
                _ => None,
            },
            flex_grow: self.flex_grow.unwrap_or(0.0),
            flex_shrink: self.flex_shrink.unwrap_or(1.0),
            ..Default::default()
        };

        if let Some(gap) = self.gap {
            style.gap = Size {
                width: LengthPercentage::Length(gap),
                height: LengthPercentage::Length(gap),
            };
        }

        let px = self.padding_x.or(self.padding).unwrap_or(0.0);
        let py = self.padding_y.or(self.padding).unwrap_or(0.0);
        style.padding = Rect {
            left: LengthPercentage::Length(px),
            right: LengthPercentage::Length(px),
            top: LengthPercentage::Length(py),
            bottom: LengthPercentage::Length(py),
        };

        if let Some(w) = &self.width {
            style.size.width = w.to_taffy();
        }
        if let Some(h) = &self.height {
            style.size.height = h.to_taffy();
        }
        if let Some(mw) = &self.min_width {
            style.min_size.width = mw.to_taffy();
        }
        if let Some(mh) = &self.min_height {
            style.min_size.height = mh.to_taffy();
        }

        style
    }

    pub fn resolved_background(&self, hovered: bool) -> Color {
        if hovered {
            if let Some(hex) = &self.hover_background_color {
                if let Some(c) = Color::from_hex(hex) {
                    return c;
                }
            }
        }
        self.background_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::TRANSPARENT)
    }

    pub fn resolved_border_color(&self) -> Color {
        self.border_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::TRANSPARENT)
    }

    pub fn resolved_text_color(&self) -> Color {
        self.color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::WHITE)
    }
}
