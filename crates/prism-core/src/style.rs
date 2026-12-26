use serde::{Deserialize, Serialize};
use taffy::prelude::*;
use taffy::{Overflow, Point};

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
            3 => {
                let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
                Some(Self {
                    r: r as f32 / 255.0,
                    g: g as f32 / 255.0,
                    b: b as f32 / 255.0,
                    a: 1.0,
                })
            }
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

    pub fn with_opacity(self, opacity: f32) -> Self {
        Self {
            a: (self.a * opacity).clamp(0.0, 1.0),
            ..self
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
            DimensionValue::Px(v) => Dimension::length(*v),
            DimensionValue::Str(s) => {
                let trimmed = s.trim();
                if trimmed == "auto" {
                    Dimension::auto()
                } else if let Some(pct) = trimmed.strip_suffix('%') {
                    pct.parse::<f32>()
                        .map(|v| Dimension::percent(v / 100.0))
                        .unwrap_or(Dimension::auto())
                } else if let Some(px) = trimmed.strip_suffix("px") {
                    px.parse::<f32>()
                        .map(Dimension::length)
                        .unwrap_or(Dimension::auto())
                } else {
                    trimmed
                        .parse::<f32>()
                        .map(Dimension::length)
                        .unwrap_or(Dimension::auto())
                }
            }
        }
    }

    pub fn to_taffy_auto(&self) -> LengthPercentageAuto {
        match self {
            DimensionValue::Px(v) => LengthPercentageAuto::length(*v),
            DimensionValue::Str(s) => {
                let trimmed = s.trim();
                if trimmed == "auto" {
                    LengthPercentageAuto::auto()
                } else if let Some(pct) = trimmed.strip_suffix('%') {
                    pct.parse::<f32>()
                        .map(|v| LengthPercentageAuto::percent(v / 100.0))
                        .unwrap_or(LengthPercentageAuto::auto())
                } else if let Some(px) = trimmed.strip_suffix("px") {
                    px.parse::<f32>()
                        .map(LengthPercentageAuto::length)
                        .unwrap_or(LengthPercentageAuto::auto())
                } else {
                    trimmed
                        .parse::<f32>()
                        .map(LengthPercentageAuto::length)
                        .unwrap_or(LengthPercentageAuto::auto())
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeStyle {
    pub display: Option<String>,
    pub overflow: Option<String>,
    pub flex_direction: Option<String>,
    pub flex_wrap: Option<String>,
    pub align_items: Option<String>,
    pub justify_content: Option<String>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub gap: Option<f32>,
    pub padding: Option<f32>,
    pub padding_x: Option<f32>,
    pub padding_y: Option<f32>,
    pub margin: Option<f32>,
    pub margin_x: Option<f32>,
    pub margin_y: Option<f32>,
    pub width: Option<DimensionValue>,
    pub height: Option<DimensionValue>,
    pub min_width: Option<DimensionValue>,
    pub min_height: Option<DimensionValue>,
    pub max_width: Option<DimensionValue>,
    pub max_height: Option<DimensionValue>,
    pub background_color: Option<String>,
    pub hover_background_color: Option<String>,
    pub gradient_to: Option<String>,
    pub border_color: Option<String>,
    pub focus_border_color: Option<String>,
    pub border_width: Option<f32>,
    pub border_radius: Option<f32>,
    pub shadow_color: Option<String>,
    pub shadow_blur: Option<f32>,
    pub shadow_offset_y: Option<f32>,
    pub opacity: Option<f32>,
    pub translate_x: Option<f32>,
    pub translate_y: Option<f32>,
    pub transition_ms: Option<f32>,
    pub layout_transition_ms: Option<f32>,
    pub direction: Option<String>,
    pub accent_color: Option<String>,
    pub color: Option<String>,
    pub placeholder_color: Option<String>,
    pub font_size: Option<f32>,
    pub text_align: Option<String>,
    pub object_fit: Option<String>,
}

impl NodeStyle {
    pub fn merge_from(&mut self, other: NodeStyle) {
        macro_rules! merge_field {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        merge_field!(display);
        merge_field!(overflow);
        merge_field!(flex_direction);
        merge_field!(flex_wrap);
        merge_field!(align_items);
        merge_field!(justify_content);
        merge_field!(flex_grow);
        merge_field!(flex_shrink);
        merge_field!(gap);
        merge_field!(padding);
        merge_field!(padding_x);
        merge_field!(padding_y);
        merge_field!(margin);
        merge_field!(margin_x);
        merge_field!(margin_y);
        merge_field!(width);
        merge_field!(height);
        merge_field!(min_width);
        merge_field!(min_height);
        merge_field!(max_width);
        merge_field!(max_height);
        merge_field!(background_color);
        merge_field!(hover_background_color);
        merge_field!(gradient_to);
        merge_field!(border_color);
        merge_field!(focus_border_color);
        merge_field!(border_width);
        merge_field!(border_radius);
        merge_field!(shadow_color);
        merge_field!(shadow_blur);
        merge_field!(shadow_offset_y);
        merge_field!(opacity);
        merge_field!(translate_x);
        merge_field!(translate_y);
        merge_field!(transition_ms);
        merge_field!(layout_transition_ms);
        merge_field!(direction);
        merge_field!(accent_color);
        merge_field!(color);
        merge_field!(placeholder_color);
        merge_field!(font_size);
        merge_field!(text_align);
        merge_field!(object_fit);
    }

    pub fn to_taffy_style(&self) -> Style {
        let display = match self.display.as_deref() {
            Some("none") => Display::None,
            _ => Display::Flex,
        };

        let is_rtl = self.direction.as_deref() == Some("rtl");
        let overflow = match self.overflow.as_deref() {
            Some("hidden") => Overflow::Hidden,
            Some("scroll") => Overflow::Scroll,
            _ => Overflow::Visible,
        };
        let mut style = Style {
            display,
            overflow: Point {
                x: overflow,
                y: overflow,
            },
            flex_direction: match (self.flex_direction.as_deref(), is_rtl) {
                (Some("row"), true) => FlexDirection::RowReverse,
                (Some("row-reverse"), true) => FlexDirection::Row,
                (Some("row"), false) => FlexDirection::Row,
                (Some("row-reverse"), false) => FlexDirection::RowReverse,
                (Some("column-reverse"), _) => FlexDirection::ColumnReverse,
                _ => FlexDirection::Column,
            },
            flex_wrap: match self.flex_wrap.as_deref() {
                Some("wrap") => FlexWrap::Wrap,
                Some("wrap-reverse") => FlexWrap::WrapReverse,
                _ => FlexWrap::NoWrap,
            },
            align_items: match self.align_items.as_deref() {
                Some("start") => AlignItems::FLEX_START,
                Some("center") => AlignItems::CENTER,
                Some("end") => AlignItems::FLEX_END,
                Some("stretch") => AlignItems::STRETCH,
                _ => AlignItems::default(),
            },
            justify_content: match self.justify_content.as_deref() {
                Some("start") => JustifyContent::FLEX_START,
                Some("center") => JustifyContent::CENTER,
                Some("end") => JustifyContent::FLEX_END,
                Some("space-between") => JustifyContent::SPACE_BETWEEN,
                Some("space-around") => JustifyContent::SPACE_AROUND,
                Some("space-evenly") => JustifyContent::SPACE_EVENLY,
                _ => JustifyContent::default(),
            },
            flex_grow: self.flex_grow.unwrap_or(0.0),
            flex_shrink: self.flex_shrink.unwrap_or(1.0),
            ..Default::default()
        };

        if let Some(gap) = self.gap {
            style.gap = Size {
                width: LengthPercentage::length(gap),
                height: LengthPercentage::length(gap),
            };
        }

        let px = self.padding_x.or(self.padding).unwrap_or(0.0);
        let py = self.padding_y.or(self.padding).unwrap_or(0.0);
        style.padding = Rect {
            left: LengthPercentage::length(px),
            right: LengthPercentage::length(px),
            top: LengthPercentage::length(py),
            bottom: LengthPercentage::length(py),
        };

        let mx = self.margin_x.or(self.margin).unwrap_or(0.0);
        let my = self.margin_y.or(self.margin).unwrap_or(0.0);
        style.margin = Rect {
            left: LengthPercentageAuto::length(mx),
            right: LengthPercentageAuto::length(mx),
            top: LengthPercentageAuto::length(my),
            bottom: LengthPercentageAuto::length(my),
        };

        if let Some(w) = &self.width {
            style.size.width = w.to_taffy();
        }
        if let Some(h) = &self.height {
            style.size.height = h.to_taffy();
        }
        if let Some(mw) = &self.min_width {
            style.min_size.width = mw.to_taffy_auto();
        }
        if let Some(mh) = &self.min_height {
            style.min_size.height = mh.to_taffy_auto();
        }
        if let Some(mw) = &self.max_width {
            style.max_size.width = mw.to_taffy_auto();
        }
        if let Some(mh) = &self.max_height {
            style.max_size.height = mh.to_taffy_auto();
        }

        style
    }

    pub fn resolved_opacity(&self) -> f32 {
        self.opacity.unwrap_or(1.0).clamp(0.0, 1.0)
    }

    pub fn resolved_background(&self, hovered: bool) -> Color {
        let opacity = self.resolved_opacity();
        if hovered
            && let Some(hex) = &self.hover_background_color
            && let Some(c) = Color::from_hex(hex)
        {
            return c.with_opacity(opacity);
        }
        self.background_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::TRANSPARENT)
            .with_opacity(opacity)
    }

    pub fn resolved_gradient_to(&self) -> Option<Color> {
        let opacity = self.resolved_opacity();
        self.gradient_to
            .as_deref()
            .and_then(Color::from_hex)
            .map(|c| c.with_opacity(opacity))
    }

    pub fn resolved_shadow_color(&self) -> Color {
        let opacity = self.resolved_opacity();
        self.shadow_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::TRANSPARENT)
            .with_opacity(opacity)
    }

    pub fn resolved_border_color(&self, focused: bool) -> Color {
        let opacity = self.resolved_opacity();
        if focused {
            if let Some(hex) = &self.focus_border_color
                && let Some(c) = Color::from_hex(hex)
            {
                return c.with_opacity(opacity);
            }
            if let Some(c) = Color::from_hex("#38bdf8") {
                return c.with_opacity(opacity);
            }
        }
        self.border_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::TRANSPARENT)
            .with_opacity(opacity)
    }

    pub fn resolved_accent_color(&self) -> Color {
        self.accent_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or_else(|| Color::from_hex("#2563eb").unwrap())
            .with_opacity(self.resolved_opacity())
    }

    pub fn resolved_text_color(&self) -> Color {
        self.color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or(Color::WHITE)
            .with_opacity(self.resolved_opacity())
    }

    pub fn resolved_placeholder_color(&self) -> Color {
        self.placeholder_color
            .as_deref()
            .and_then(Color::from_hex)
            .unwrap_or_else(|| Color::from_hex("#64748b").unwrap())
            .with_opacity(self.resolved_opacity())
    }
}
