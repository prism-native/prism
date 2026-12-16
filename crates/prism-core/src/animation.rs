use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::node::ElementId;
use crate::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    EaseOut,
    EaseInOut,
    Spring,
}

impl Easing {
    pub fn from_str_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "linear" => Self::Linear,
            "ease-in-out" | "easeinout" => Self::EaseInOut,
            "spring" => Self::Spring,
            _ => Self::EaseOut,
        }
    }

    pub fn eval(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseOut => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::Spring => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - (-6.5 * t).exp() * (t * std::f32::consts::PI * 2.5).cos()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimProp {
    TranslateX,
    TranslateY,
    Opacity,
}

#[derive(Debug, Clone)]
struct ScalarTween {
    from: f32,
    to: f32,
    start: Instant,
    duration: Duration,
    easing: Easing,
}

#[derive(Debug, Clone)]
struct ColorTween {
    from: Color,
    to: Color,
    start: Instant,
    duration: Duration,
    easing: Easing,
}

#[derive(Debug, Clone)]
struct RectTween {
    from: [f32; 4],
    to: [f32; 4],
    start: Instant,
    duration: Duration,
    easing: Easing,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AnimatedValues {
    pub translate_x: Option<f32>,
    pub translate_y: Option<f32>,
    pub opacity: Option<f32>,
    pub background: Option<Color>,
    pub rect: Option<[f32; 4]>,
}

#[derive(Default)]
pub struct Animator {
    scalars: HashMap<(ElementId, AnimProp), ScalarTween>,
    colors: HashMap<ElementId, ColorTween>,
    rects: HashMap<ElementId, RectTween>,
    settled_scalars: HashMap<(ElementId, AnimProp), f32>,
}

impl Animator {
    pub fn reset(&mut self) {
        self.scalars.clear();
        self.colors.clear();
        self.rects.clear();
        self.settled_scalars.clear();
    }

    pub fn animate_scalar(
        &mut self,
        id: ElementId,
        prop: AnimProp,
        default_from: f32,
        to: f32,
        duration_ms: f32,
        easing: Easing,
    ) {
        let now = Instant::now();
        let current = self.sample_scalar(id, prop, now).unwrap_or(default_from);
        if duration_ms <= 0.5 {
            self.scalars.remove(&(id, prop));
            self.settled_scalars.insert((id, prop), to);
            return;
        }
        self.scalars.insert(
            (id, prop),
            ScalarTween {
                from: current,
                to,
                start: now,
                duration: Duration::from_secs_f32((duration_ms / 1000.0).max(0.001)),
                easing,
            },
        );
    }

    pub fn animate_bg_color(
        &mut self,
        id: ElementId,
        from: Color,
        to: Color,
        duration_ms: f32,
        easing: Easing,
    ) {
        if duration_ms <= 0.5 || from == to {
            self.colors.remove(&id);
            return;
        }
        let now = Instant::now();
        let start_color = self.sample_color(id, now).unwrap_or(from);
        self.colors.insert(
            id,
            ColorTween {
                from: start_color,
                to,
                start: now,
                duration: Duration::from_secs_f32((duration_ms / 1000.0).max(0.001)),
                easing,
            },
        );
    }

    fn sample_scalar(&self, id: ElementId, prop: AnimProp, now: Instant) -> Option<f32> {
        if let Some(tw) = self.scalars.get(&(id, prop)) {
            let elapsed = now.saturating_duration_since(tw.start).as_secs_f32();
            let t = (elapsed / tw.duration.as_secs_f32()).clamp(0.0, 1.0);
            let k = tw.easing.eval(t);
            return Some(tw.from + (tw.to - tw.from) * k);
        }
        self.settled_scalars.get(&(id, prop)).copied()
    }

    fn sample_color(&self, id: ElementId, now: Instant) -> Option<Color> {
        let tw = self.colors.get(&id)?;
        let elapsed = now.saturating_duration_since(tw.start).as_secs_f32();
        let t = (elapsed / tw.duration.as_secs_f32()).clamp(0.0, 1.0);
        let k = tw.easing.eval(t);
        Some(Color {
            r: tw.from.r + (tw.to.r - tw.from.r) * k,
            g: tw.from.g + (tw.to.g - tw.from.g) * k,
            b: tw.from.b + (tw.to.b - tw.from.b) * k,
            a: tw.from.a + (tw.to.a - tw.from.a) * k,
        })
    }

    pub fn animate_rect(
        &mut self,
        id: ElementId,
        from: [f32; 4],
        to: [f32; 4],
        duration_ms: f32,
        easing: Easing,
    ) {
        let diff = (from[0] - to[0]).abs()
            + (from[1] - to[1]).abs()
            + (from[2] - to[2]).abs()
            + (from[3] - to[3]).abs();
        if duration_ms <= 0.5 || diff < 0.5 {
            self.rects.remove(&id);
            return;
        }
        let now = Instant::now();
        let current = self.sample_rect(id, now).unwrap_or(from);
        self.rects.insert(
            id,
            RectTween {
                from: current,
                to,
                start: now,
                duration: Duration::from_secs_f32((duration_ms / 1000.0).max(0.001)),
                easing,
            },
        );
    }

    fn sample_rect(&self, id: ElementId, now: Instant) -> Option<[f32; 4]> {
        let tw = self.rects.get(&id)?;
        let elapsed = now.saturating_duration_since(tw.start).as_secs_f32();
        let t = (elapsed / tw.duration.as_secs_f32()).clamp(0.0, 1.0);
        let k = tw.easing.eval(t);
        Some([
            tw.from[0] + (tw.to[0] - tw.from[0]) * k,
            tw.from[1] + (tw.to[1] - tw.from[1]) * k,
            tw.from[2] + (tw.to[2] - tw.from[2]) * k,
            tw.from[3] + (tw.to[3] - tw.from[3]) * k,
        ])
    }

    pub fn values_for(&self, id: ElementId) -> AnimatedValues {
        let now = Instant::now();
        AnimatedValues {
            translate_x: self.sample_scalar(id, AnimProp::TranslateX, now),
            translate_y: self.sample_scalar(id, AnimProp::TranslateY, now),
            opacity: self.sample_scalar(id, AnimProp::Opacity, now),
            background: self.sample_color(id, now),
            rect: self.sample_rect(id, now),
        }
    }

    pub fn has_active(&self) -> bool {
        !self.scalars.is_empty() || !self.colors.is_empty() || !self.rects.is_empty()
    }

    /// Prunes finished tweens (storing their final settled values) and returns true if animations remain active.
    pub fn tick(&mut self) -> bool {
        let now = Instant::now();
        let mut finished_scalars = Vec::new();
        for (&key, tw) in &self.scalars {
            if now.saturating_duration_since(tw.start) >= tw.duration {
                finished_scalars.push((key, tw.to));
            }
        }
        for (key, final_val) in finished_scalars {
            self.scalars.remove(&key);
            self.settled_scalars.insert(key, final_val);
        }

        self.colors
            .retain(|_, tw| now.saturating_duration_since(tw.start) < tw.duration);
        self.rects
            .retain(|_, tw| now.saturating_duration_since(tw.start) < tw.duration);

        self.has_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints_are_exact() {
        for easing in [
            Easing::Linear,
            Easing::EaseOut,
            Easing::EaseInOut,
            Easing::Spring,
        ] {
            assert!((easing.eval(0.0) - 0.0).abs() < 0.001);
            assert!((easing.eval(1.0) - 1.0).abs() < 0.001);
        }
    }

    #[test]
    fn animator_settles_and_clears() {
        let mut anim = Animator::default();
        anim.animate_scalar(1, AnimProp::TranslateY, 0.0, 20.0, 1.0, Easing::EaseOut);
        assert!(anim.has_active());
        std::thread::sleep(Duration::from_millis(5));
        assert!(!anim.tick());
        let vals = anim.values_for(1);
        assert_eq!(vals.translate_y, Some(20.0));
    }

    #[test]
    fn layout_rect_tween_interpolates_and_completes() {
        let mut anim = Animator::default();
        anim.animate_rect(
            2,
            [0.0, 0.0, 100.0, 40.0],
            [50.0, 20.0, 200.0, 40.0],
            2.0,
            Easing::EaseOut,
        );
        assert!(anim.has_active());
        assert!(anim.values_for(2).rect.is_some());
        std::thread::sleep(Duration::from_millis(6));
        assert!(!anim.tick());
    }
}
