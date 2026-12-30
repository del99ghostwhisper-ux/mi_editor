use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn gen_id() -> String { Uuid::new_v4().to_string() }

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct BezierHandle { pub x: f32, pub y: f32 }

impl BezierHandle {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn default_handle() -> Self { Self { x: 1.0 / 3.0, y: 1.0 / 3.0 } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Easing { Linear, Hold, EaseIn, EaseOut, EaseInOut, Bezier }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnimProperty {
    Opacity, Scale, Rotation, PositionX, PositionY, Volume,
}

impl AnimProperty {
    pub const ALL: [AnimProperty; 6] = [
        AnimProperty::Opacity, AnimProperty::Scale, AnimProperty::Rotation,
        AnimProperty::PositionX, AnimProperty::PositionY, AnimProperty::Volume,
    ];
    pub fn label(&self) -> &'static str {
        match self {
            Self::Opacity => "Opacidad", Self::Scale => "Escala",
            Self::Rotation => "Rotación", Self::PositionX => "Pos. X",
            Self::PositionY => "Pos. Y", Self::Volume => "Volumen",
        }
    }
    pub fn default_value(&self) -> f32 {
        match self {
            Self::Opacity => 1.0, Self::Scale => 1.0, Self::Rotation => 0.0,
            Self::PositionX => 0.0, Self::PositionY => 0.0, Self::Volume => 1.0,
        }
    }
    pub fn range(&self) -> (f32, f32) {
        match self {
            Self::Opacity => (0.0, 1.0), Self::Scale => (0.1, 3.0),
            Self::Rotation => (-180.0, 180.0), Self::PositionX => (-1.0, 1.0),
            Self::PositionY => (-1.0, 1.0), Self::Volume => (0.0, 2.0),
        }
    }
    pub fn unit(&self) -> &'static str {
        match self {
            Self::Opacity => "%", Self::Scale => "×", Self::Rotation => "°", _ => "",
        }
    }
    pub fn curve_range(&self) -> (f32, f32) {
        let (s, e) = self.range();
        let span = e - s; let pad = span * 0.2;
        (s - pad, e + pad)
    }
    pub fn from_index(idx: i32) -> AnimProperty {
        match idx {
            0 => Self::Opacity, 1 => Self::Scale, 2 => Self::Rotation,
            3 => Self::PositionX, 4 => Self::PositionY, 5 => Self::Volume,
            _ => Self::Opacity,
        }
    }
    pub fn index(&self) -> i32 {
        match self {
            Self::Opacity => 0, Self::Scale => 1, Self::Rotation => 2,
            Self::PositionX => 3, Self::PositionY => 4, Self::Volume => 5,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keyframe {
    pub id: String,
    pub property: AnimProperty,
    pub source_time_us: i64,
    pub value: f32,
    pub easing: Easing,
    pub out_handle: BezierHandle,
    pub in_handle: BezierHandle,
}

impl Keyframe {
    pub fn new(property: AnimProperty, source_time_us: i64, value: f32) -> Self {
        Self {
            id: gen_id(), property, source_time_us, value, easing: Easing::Linear,
            out_handle: BezierHandle::default_handle(),
            in_handle: BezierHandle::default_handle(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum HandleKind { In, Out }

pub struct CubicBezier;

impl CubicBezier {
    pub fn solve(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
        if x <= 0.0 { return 0.0; }
        if x >= 1.0 { return 1.0; }
        let s = Self::solve_s_for_x(x1, x2, x);
        Self::sample(s, y1, y2)
    }
    fn sample(s: f32, a1: f32, a2: f32) -> f32 {
        let t = 1.0 - s;
        3.0 * t * t * s * a1 + 3.0 * t * s * s * a2 + s * s * s
    }
    fn derivative(s: f32, a1: f32, a2: f32) -> f32 {
        let t = 1.0 - s;
        3.0 * t * t * a1 + 6.0 * t * s * (a2 - a1) + 3.0 * s * s * (1.0 - a2)
    }
    fn solve_s_for_x(x1: f32, x2: f32, x: f32) -> f32 {
        let mut s = x;
        for _ in 0..8 {
            let err = Self::sample(s, x1, x2) - x;
            if err.abs() < 1e-6 { return s; }
            let d = Self::derivative(s, x1, x2);
            if d.abs() < 1e-6 { continue; }
            s -= err / d;
        }
        let mut lo = 0.0; let mut hi = 1.0; s = x;
        for _ in 0..24 {
            let err = Self::sample(s, x1, x2) - x;
            if err.abs() < 1e-6 { return s; }
            if err < 0.0 { lo = s; } else { hi = s; }
            s = (lo + hi) * 0.5;
        }
        s
    }
}

pub struct KeyframeEvaluator;

impl KeyframeEvaluator {
    pub fn evaluate(keyframes: &[Keyframe], property: AnimProperty, source_time_us: i64) -> f32 {
        let mut ks: Vec<&Keyframe> = keyframes.iter().filter(|k| k.property == property).collect();
        if ks.is_empty() { return property.default_value(); }
        ks.sort_by_key(|k| k.source_time_us);
        if source_time_us <= ks.first().unwrap().source_time_us { return ks.first().unwrap().value; }
        if source_time_us >= ks.last().unwrap().source_time_us { return ks.last().unwrap().value; }
        let mut lo = 0usize; let mut hi = ks.len() - 1;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if ks[mid].source_time_us <= source_time_us { lo = mid; } else { hi = mid; }
        }
        let a = ks[lo]; let b = ks[hi];
        let duration = ((b.source_time_us - a.source_time_us) as f32).max(1.0);
        let progress = (source_time_us - a.source_time_us) as f32 / duration;
        let y = match a.easing {
            Easing::Hold => return a.value,
            Easing::Linear => progress,
            Easing::EaseIn => CubicBezier::solve(0.42, 0.0, 1.0, 1.0, progress),
            Easing::EaseOut => CubicBezier::solve(0.0, 0.0, 0.58, 1.0, progress),
            Easing::EaseInOut => CubicBezier::solve(0.42, 0.0, 0.58, 1.0, progress),
            Easing::Bezier => CubicBezier::solve(
                a.out_handle.x, a.out_handle.y,
                1.0 - b.in_handle.x, 1.0 - b.in_handle.y, progress),
        };
        a.value + (b.value - a.value) * y
    }
    pub fn upsert(keyframes: &mut Vec<Keyframe>, property: AnimProperty, source_time_us: i64, value: f32) {
        if let Some(kf) = keyframes.iter_mut().find(|k| {
            k.property == property && (k.source_time_us - source_time_us).abs() < 50_000
        }) {
            kf.value = value;
        } else {
            keyframes.push(Keyframe::new(property, source_time_us, value));
        }
    }
    pub fn move_kf(keyframes: &mut [Keyframe], id: &str, new_time_us: i64, new_value: f32) {
        for kf in keyframes.iter_mut() {
            if kf.id == id {
                kf.source_time_us = new_time_us.max(0);
                kf.value = new_value;
            }
        }
    }
    pub fn set_handle(keyframes: &mut [Keyframe], id: &str, kind: HandleKind, handle: BezierHandle) {
        for kf in keyframes.iter_mut() {
            if kf.id == id {
                match kind {
                    HandleKind::In => { kf.in_handle = handle; kf.easing = Easing::Bezier; }
                    HandleKind::Out => { kf.out_handle = handle; kf.easing = Easing::Bezier; }
                }
            }
        }
    }
    pub fn delete(keyframes: &mut Vec<Keyframe>, id: &str) { keyframes.retain(|k| k.id != id); }
    pub fn sorted_for(keyframes: &[Keyframe], property: AnimProperty) -> Vec<Keyframe> {
        let mut out: Vec<Keyframe> = keyframes.iter()
            .filter(|k| k.property == property).cloned().collect();
        out.sort_by_key(|k| k.source_time_us);
        out
    }
}
