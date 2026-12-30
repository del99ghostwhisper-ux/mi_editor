use crate::keyframe::{
    AnimProperty, BezierHandle, CubicBezier, Easing, HandleKind, Keyframe, KeyframeEvaluator,
};

#[derive(Clone, Debug)]
pub struct CurvePoint {
    pub id: String, pub x: f32, pub y: f32, pub selected: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HandlePoint { pub x: f32, pub y: f32, pub visible: bool }

#[derive(Clone, Debug)]
pub enum HitResult {
    Handle { keyframe_id: String, kind: HandleKind },
    Keyframe(String),
    Empty,
}

pub fn time_to_norm_x(time_us: i64, duration_us: i64) -> f32 {
    if duration_us <= 0 { return 0.0; }
    (time_us as f32 / duration_us as f32).clamp(0.0, 1.0)
}
pub fn value_to_norm_y(value: f32, property: AnimProperty) -> f32 {
    let (min, max) = property.curve_range();
    let range = (max - min).max(1e-6);
    1.0 - ((value - min) / range).clamp(0.0, 1.0)
}
pub fn norm_x_to_time(x_norm: f32, duration_us: i64) -> i64 {
    (x_norm.clamp(0.0, 1.0) as f64 * duration_us as f64) as i64
}
pub fn norm_y_to_value(y_norm: f32, property: AnimProperty) -> f32 {
    let (min, max) = property.curve_range();
    min + (1.0 - y_norm.clamp(0.0, 1.0)) * (max - min)
}

pub fn build_curve_path_svg(keyframes: &[Keyframe], property: AnimProperty, duration_us: i64) -> String {
    let sorted = KeyframeEvaluator::sorted_for(keyframes, property);
    if sorted.is_empty() { return String::new(); }
    if sorted.len() == 1 {
        let x = time_to_norm_x(sorted[0].source_time_us, duration_us);
        let y = value_to_norm_y(sorted[0].value, property);
        return format!("M {:.4} {:.4} L {:.4} {:.4}", x, y, x, y);
    }
    let mut path = String::new();
    let samples = 48;
    for i in 0..sorted.len() - 1 {
        let a = &sorted[i]; let b = &sorted[i + 1];
        let start_x = time_to_norm_x(a.source_time_us, duration_us);
        let end_x = time_to_norm_x(b.source_time_us, duration_us);
        let from = if i == 0 { 0 } else { 1 };
        for j in from..=samples {
            let p = j as f32 / samples as f32;
            let yf = match a.easing {
                Easing::Hold => 0.0,
                Easing::Linear => p,
                Easing::EaseIn => CubicBezier::solve(0.42, 0.0, 1.0, 1.0, p),
                Easing::EaseOut => CubicBezier::solve(0.0, 0.0, 0.58, 1.0, p),
                Easing::EaseInOut => CubicBezier::solve(0.42, 0.0, 0.58, 1.0, p),
                Easing::Bezier => CubicBezier::solve(
                    a.out_handle.x, a.out_handle.y,
                    1.0 - b.in_handle.x, 1.0 - b.in_handle.y, p),
            };
            let value = a.value + (b.value - a.value) * yf;
            let px = start_x + (end_x - start_x) * p;
            let py = value_to_norm_y(value, property);
            if path.is_empty() { path.push_str(&format!("M {:.4} {:.4}", px, py)); }
            else { path.push_str(&format!(" L {:.4} {:.4}", px, py)); }
        }
    }
    path
}

pub fn keyframe_positions_norm(keyframes: &[Keyframe], property: AnimProperty,
    selected_id: Option<&str>, duration_us: i64) -> Vec<CurvePoint> {
    KeyframeEvaluator::sorted_for(keyframes, property).into_iter().map(|kf| CurvePoint {
        id: kf.id.clone(),
        x: time_to_norm_x(kf.source_time_us, duration_us),
        y: value_to_norm_y(kf.value, property),
        selected: selected_id.map(|s| s == kf.id).unwrap_or(false),
    }).collect()
}

pub fn handle_positions_norm(keyframes: &[Keyframe], property: AnimProperty,
    selected_id: Option<&str>, duration_us: i64) -> (HandlePoint, HandlePoint) {
    let sorted = KeyframeEvaluator::sorted_for(keyframes, property);
    let none = HandlePoint::default();
    let sel_id = match selected_id { Some(id) => id, None => return (none, none) };
    let idx = match sorted.iter().position(|k| k.id == sel_id) { Some(i) => i, None => return (none, none) };
    let sel = &sorted[idx];
    let sel_x = time_to_norm_x(sel.source_time_us, duration_us);
    let sel_y = value_to_norm_y(sel.value, property);
    let out_h = sorted.get(idx + 1).map(|next| {
        let nx = time_to_norm_x(next.source_time_us, duration_us);
        let ny = value_to_norm_y(next.value, property);
        HandlePoint { x: sel_x + (nx - sel_x) * sel.out_handle.x,
            y: sel_y - sel.out_handle.y * (ny - sel_y), visible: true }
    }).unwrap_or(none);
    let in_h = idx.checked_sub(1).and_then(|i| sorted.get(i)).map(|prev| {
        let px = time_to_norm_x(prev.source_time_us, duration_us);
        let py = value_to_norm_y(prev.value, property);
        HandlePoint { x: sel_x - (sel_x - px) * sel.in_handle.x,
            y: sel_y + sel.in_handle.y * (sel_y - py), visible: true }
    }).unwrap_or(none);
    (in_h, out_h)
}

fn dist(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt()
}

pub fn hit_test(x_norm: f32, y_norm: f32, keyframes: &[Keyframe], property: AnimProperty,
    selected_id: Option<&str>, duration_us: i64, radius_norm: f32) -> HitResult {
    let (in_h, out_h) = handle_positions_norm(keyframes, property, selected_id, duration_us);
    if out_h.visible && dist(x_norm, y_norm, out_h.x, out_h.y) <= radius_norm {
        if let Some(id) = selected_id {
            return HitResult::Handle { keyframe_id: id.to_string(), kind: HandleKind::Out };
        }
    }
    if in_h.visible && dist(x_norm, y_norm, in_h.x, in_h.y) <= radius_norm {
        if let Some(id) = selected_id {
            return HitResult::Handle { keyframe_id: id.to_string(), kind: HandleKind::In };
        }
    }
    for p in keyframe_positions_norm(keyframes, property, selected_id, duration_us) {
        if dist(x_norm, y_norm, p.x, p.y) <= radius_norm {
            return HitResult::Keyframe(p.id);
        }
    }
    HitResult::Empty
}

pub fn compute_handle_from_drag(keyframe_id: &str, kind: HandleKind,
    drag_x_norm: f32, drag_y_norm: f32, keyframes: &[Keyframe],
    property: AnimProperty, duration_us: i64) -> BezierHandle {
    let sorted = KeyframeEvaluator::sorted_for(keyframes, property);
    let idx = match sorted.iter().position(|k| k.id == keyframe_id) {
        Some(i) => i, None => return BezierHandle::default_handle(),
    };
    let kf = &sorted[idx];
    let new_time = norm_x_to_time(drag_x_norm, duration_us);
    let new_value = norm_y_to_value(drag_y_norm, property);
    let neighbor = match kind {
        HandleKind::Out => sorted.get(idx + 1),
        HandleKind::In => idx.checked_sub(1).and_then(|i| sorted.get(i)),
    };
    let neighbor = match neighbor { Some(n) => n, None => return BezierHandle::default_handle() };
    let segment_duration = ((neighbor.source_time_us - kf.source_time_us).abs() as f32).max(1.0);
    let segment_delta = neighbor.value - kf.value;
    match kind {
        HandleKind::Out => BezierHandle {
            x: ((new_time - kf.source_time_us) as f32 / segment_duration).clamp(0.0, 1.0),
            y: if segment_delta.abs() > 1e-5 { (kf.value - new_value) / segment_delta }
               else { (kf.value - new_value).clamp(-1.0, 2.0) },
        },
        HandleKind::In => BezierHandle {
            x: ((kf.source_time_us - new_time) as f32 / segment_duration).clamp(0.0, 1.0),
            y: if segment_delta.abs() > 1e-5 { (new_value - kf.value) / segment_delta }
               else { (new_value - kf.value).clamp(-1.0, 2.0) },
        },
    }
}
