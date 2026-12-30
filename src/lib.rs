
mod keyframe;
mod curve_editor;

use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(not(target_os = "android"))]

// --- Stubs Android ---
#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub enum ClipProperty {
    Opacity(f32),
    Volume(f32),
    Transform { scale: f32, rotation_deg: f32, translate_x: f32, translate_y: f32 },
}

#[cfg(target_os = "android")]
#[derive(Debug)]
pub struct Editor;

#[cfg(target_os = "android")]
impl Editor {
    pub fn new(_timeline: Timeline) -> Self { Editor }
    pub fn apply(&self, _cmd: &Command) -> Result<(), String> { Ok(()) }
    pub fn undo(&self) {}
    pub fn redo(&self) {}
    pub fn current(&self) -> Timeline { Timeline }
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub enum Command {
    SetClipProperty { clip: String, property: ClipProperty },
    SplitClip { clip: String, at: std::time::Duration },
    DuplicateClip { clip: String },
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub struct Timeline;

#[cfg(target_os = "android")]
impl Timeline {
    pub fn builder() -> TimelineBuilder { TimelineBuilder }
}

#[cfg(target_os = "android")]
pub struct TimelineBuilder;

#[cfg(target_os = "android")]
impl TimelineBuilder {
    pub fn canvas(self, _w: u32, _h: u32) -> Self { self }
    pub fn frame_rate(self, _fps: f32) -> Self { self }
    pub fn video_track(self, _clips: Vec<Clip>) -> Self { self }
    pub fn build(self) -> Result<Timeline, String> { Ok(Timeline) }
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub struct Clip;

#[cfg(target_os = "android")]
impl Clip {
    pub fn new(_path: &str) -> Self { Clip }
    pub fn duration(&self) -> Option<std::time::Duration> { None }
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub struct EncoderConfig;

#[cfg(target_os = "android")]
impl EncoderConfig {
    pub fn builder() -> EncoderConfigBuilder { EncoderConfigBuilder }
}

#[cfg(target_os = "android")]
pub struct EncoderConfigBuilder;

#[cfg(target_os = "android")]
impl EncoderConfigBuilder {
    pub fn build(self) -> EncoderConfig { EncoderConfig }
}
// ---------------------------------------------------------

#[cfg(not(target_os = "android"))]
use avio::{Clip, Command, Editor, EncoderConfig, Timeline, ClipProperty};
// ---------------------------------------------------------

use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};

use keyframe::{AnimProperty, HandleKind, Keyframe, KeyframeEvaluator};

slint::include_modules!();

#[derive(Clone)]
struct ClipState {
    id: String, label: String, duration_us: i64, keyframes: Vec<Keyframe>,
}

#[derive(Clone)]
enum DragState {
    Keyframe(String),
    Handle { id: String, kind: HandleKind },
}

struct AppState {
    editor: Editor,
    clips: Vec<ClipState>,
    selected_clip: Option<String>,
    selected_property: AnimProperty,
    selected_keyframe: Option<String>,
    playhead_us: i64,
    is_playing: bool,
    drag_state: Option<DragState>,
    pointer_down_x: f32,
    pointer_down_y: f32,
}

impl AppState {
    fn new(#[cfg(not(target_os = "android"))] timeline: Timeline) -> Self {
        let mut kf_bezier = Keyframe::new(AnimProperty::Opacity, 5_000_000, 1.0);
        kf_bezier.easing = keyframe::Easing::Bezier;
        let clips = vec![
            ClipState { id: "1".into(), label: "clip_01".into(), duration_us: 5_000_000,
                keyframes: vec![Keyframe::new(AnimProperty::Opacity, 0, 0.0), kf_bezier] },
            ClipState { id: "2".into(), label: "clip_02".into(), duration_us: 5_000_000, keyframes: vec![] },
            ClipState { id: "3".into(), label: "clip_03".into(), duration_us: 5_000_000, keyframes: vec![] },
            ClipState { id: "4".into(), label: "clip_04".into(), duration_us: 5_000_000, keyframes: vec![] },
        ];
        Self {
            #[cfg(not(target_os = "android"))]
            editor: Editor::new(timeline),
            #[cfg(target_os = "android")]
            editor: Editor, clips,
            selected_clip: Some("1".into()),
            selected_property: AnimProperty::Opacity,
            selected_keyframe: None,
            playhead_us: 0, is_playing: false,
            drag_state: None, pointer_down_x: 0.0, pointer_down_y: 0.0,
        }
    }
    fn selected_clip_id(&self) -> Option<String> {
        self.selected_clip.clone().or_else(|| self.clips.first().map(|c| c.id.clone()))
    }
    fn selected_clip_state(&self) -> Option<&ClipState> {
        let id = self.selected_clip_id()?;
        self.clips.iter().find(|c| c.id == id)
    }
    fn total_duration_us(&self) -> i64 {
        self.clips.iter().map(|c| c.duration_us).sum()
    }
    fn timeline_to_source(&self, timeline_us: i64) -> (Option<String>, i64) {
        let mut cursor = 0i64;
        for clip in &self.clips {
            if timeline_us < cursor + clip.duration_us {
                return (Some(clip.id.clone()), timeline_us - cursor);
            }
            cursor += clip.duration_us;
        }
        (None, 0)
    }
    fn selected_source_time_us(&self) -> Option<i64> {
        let sel_id = self.selected_clip_id()?;
        let (active_id, source_us) = self.timeline_to_source(self.playhead_us);
        if active_id.as_deref() == Some(sel_id.as_str()) { Some(source_us) } else { None }
    }
    fn evaluate_current(&self, property: AnimProperty) -> f32 {
        let clip = match self.selected_clip_state() { Some(c) => c, None => return property.default_value() };
        let source_us = self.selected_source_time_us().unwrap_or(0);
        KeyframeEvaluator::evaluate(&clip.keyframes, property, source_us)
    }
    #[cfg(not(target_os = "android"))]
    fn sync_to_engine(&mut self) {
        let clip_id = match self.selected_clip_id() { Some(id) => id, None => return };
        let _ = self.editor.apply(&Command::SetClipProperty {
            clip: clip_id.clone(),
            property: ClipProperty::Opacity(self.evaluate_current(AnimProperty::Opacity)),
        });
        let _ = self.editor.apply(&Command::SetClipProperty {
            clip: clip_id.clone(),
            property: ClipProperty::Volume(self.evaluate_current(AnimProperty::Volume)),
        });
        let _ = self.editor.apply(&Command::SetClipProperty {
            clip: clip_id,
            property: ClipProperty::Transform {
                scale: self.evaluate_current(AnimProperty::Scale),
                rotation_deg: self.evaluate_current(AnimProperty::Rotation),
                translate_x: self.evaluate_current(AnimProperty::PositionX),
                translate_y: self.evaluate_current(AnimProperty::PositionY),
            },
        });
    }
    fn add_or_update_keyframe_at_playhead(&mut self) {
        let source_us = match self.selected_source_time_us() { Some(t) => t, None => return };
        let prop = self.selected_property;
        let value = self.evaluate_current(prop);
        let clip_id = match self.selected_clip_id() { Some(id) => id, None => return };
        if let Some(clip) = self.clips.iter_mut().find(|c| c.id == clip_id) {
            KeyframeEvaluator::upsert(&mut clip.keyframes, prop, source_us, value);
        }
        self.sync_to_engine();
    }
    fn delete_selected_keyframe(&mut self) {
        let clip_id = match self.selected_clip_id() { Some(id) => id, None => return };
        let prop = self.selected_property;
        let sel = self.selected_keyframe.clone();
        if let Some(clip) = self.clips.iter_mut().find(|c| c.id == clip_id) {
            if let Some(id) = sel {
                KeyframeEvaluator::delete(&mut clip.keyframes, &id);
                self.selected_keyframe = None;
            } else {
                let sorted = KeyframeEvaluator::sorted_for(&clip.keyframes, prop);
                if let Some(kf) = sorted.iter().min_by_key(|k| (k.source_time_us - self.playhead_us).abs()) {
                    KeyframeEvaluator::delete(&mut clip.keyframes, &kf.id);
                }
            }
        }
        self.sync_to_engine();
    }

    /// Añade un clip desde una ruta local al estado de la UI.
    #[cfg(not(target_os = "android"))]
    fn add_clip_from_path(&mut self, path: &str) -> Result<(), String> {
        let p = std::path::Path::new(path);
        if !p.exists() {
            return Err(format!("Archivo no existe: {}", path));
        }
        let clip = Clip::new(path);
        let duration_us = clip.duration()
            .map(|d| d.as_micros() as i64)
            .unwrap_or(5_000_000);
        let label = p.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("clip")
            .to_string();
        let id = format!("clip_{}", self.clips.len() + 1);
        self.clips.push(ClipState {
            id: id.clone(), label, duration_us, keyframes: vec![],
        });
        self.selected_clip = Some(id);
        Ok(())
    }
}

fn format_time(us: i64) -> String {
    let total_sec = us / 1_000_000;
    format!("{:02}:{:02}", total_sec / 60, total_sec % 60)
}
fn format_value(value: f32, property: AnimProperty) -> String {
    match property {
        AnimProperty::Opacity => format!("{}%", (value * 100.0) as i32),
        AnimProperty::Rotation => format!("{}°", value as i32),
        AnimProperty::Scale => format!("{:.2}×", value),
        _ => format!("{:.2}", value),
    }
}

fn build_slint_timeline(state: &AppState) -> Vec<TimelineClip> {
    let total = state.total_duration_us().max(1);
    let sel_prop = state.selected_property;
    let sel_clip = state.selected_clip_id();
    let mut out = Vec::with_capacity(state.clips.len());
    let mut cursor = 0i64;
    for clip in &state.clips {
        let offset_x = cursor as f32 / total as f32;
        let width_frac = clip.duration_us as f32 / total as f32;
        let keyframe_xs: Vec<f32> = clip.keyframes.iter()
            .filter(|k| k.property == sel_prop)
            .map(|k| (k.source_time_us as f32 / clip.duration_us.max(1) as f32).clamp(0.0, 1.0))
            .collect();
        out.push(TimelineClip {
            id: clip.id.clone().into(), label: clip.label.clone().into(),
            offset_x, width_frac,
            is_selected: sel_clip.as_deref() == Some(clip.id.as_str()),
            keyframe_xs: ModelRc::new(VecModel::from(keyframe_xs)),
        });
        cursor += clip.duration_us;
    }
    out
}

fn refresh_all(weak: &slint::Weak<EditorWindow>, state: &AppState) {
    refresh_timeline(weak, state);
    refresh_preview_overlay(weak, state);
    refresh_curve_editor(weak, state, state.selected_property);
}

fn refresh_timeline(weak: &slint::Weak<EditorWindow>, state: &AppState) {
    let total = state.total_duration_us();
    let playhead_x = if total > 0 { (state.playhead_us as f32 / total as f32).clamp(0.0, 1.0) } else { 0.0 };
    let clips = build_slint_timeline(state);
    if let Some(w) = weak.upgrade() {
        w.set_playhead_x(playhead_x);
        w.set_timeline_clips(ModelRc::new(VecModel::from(clips)));
    }
}

fn refresh_preview_overlay(weak: &slint::Weak<EditorWindow>, state: &AppState) {
    let prop = state.selected_property;
    let value = state.evaluate_current(prop);
    let total = state.total_duration_us();
    if let Some(w) = weak.upgrade() {
        w.set_preview_property_label(prop.label().into());
        w.set_preview_property_value(format_value(value, prop).into());
        w.set_preview_time(format_time(state.playhead_us).into());
        w.set_preview_total_time(format_time(total).into());
    }
}

fn refresh_curve_editor(weak: &slint::Weak<EditorWindow>, state: &AppState, property: AnimProperty) {
    let clip = match state.selected_clip_state() { Some(c) => c, None => return };
    let duration_us = clip.duration_us;
    let path = curve_editor::build_curve_path_svg(&clip.keyframes, property, duration_us);
    let positions = curve_editor::keyframe_positions_norm(
        &clip.keyframes, property, state.selected_keyframe.as_deref(), duration_us);
    let (in_h, out_h) = curve_editor::handle_positions_norm(
        &clip.keyframes, property, state.selected_keyframe.as_deref(), duration_us);
    let playhead_x = state.selected_source_time_us()
        .map(|t| (t as f32 / duration_us.max(1) as f32).clamp(0.0, 1.0)).unwrap_or(-1.0);
    let playhead_y = state.selected_source_time_us()
        .map(|t| {
            let v = KeyframeEvaluator::evaluate(&clip.keyframes, property, t);
            curve_editor::value_to_norm_y(v, property)
        }).unwrap_or(0.0);
    let (sel_x, sel_y, has_sel) = state.selected_keyframe.as_deref()
        .and_then(|id| positions.iter().find(|p| p.id == id))
        .map(|p| (p.x, p.y, true)).unwrap_or((0.0, 0.0, false));
    if let Some(w) = weak.upgrade() {
        w.set_curve_path(path.into());
        w.set_curve_keyframes(positions.into_iter().map(|p| CurveKeyframe {
            id: p.id.into(), x: p.x, y: p.y, selected: p.selected,
        }).collect::<Vec<_>>().into());
        w.set_curve_handle_in_x(in_h.x);
        w.set_curve_handle_in_y(in_h.y);
        w.set_curve_handle_in_visible(in_h.visible);
        w.set_curve_handle_out_x(out_h.x);
        w.set_curve_handle_out_y(out_h.y);
        w.set_curve_handle_out_visible(out_h.visible);
        w.set_curve_playhead_x(playhead_x);
        w.set_curve_playhead_y(playhead_y);
        w.set_curve_selected_x(sel_x);
        w.set_curve_selected_y(sel_y);
        w.set_curve_has_selection(has_sel);
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Slint init");
    start_editor();
}

#[cfg(not(target_os = "android"))]
fn main() { start_editor(); }

#[cfg(not(target_os = "android"))]
fn start_editor() {
    let timeline = Timeline::builder()
        .canvas(1920, 1080).frame_rate(30.0)
        .video_track(vec![Clip::new("input.mp4")])
        .build().expect("timeline inválido");
    let state = Arc::new(Mutex::new(AppState::new(timeline)));
    let window = EditorWindow::new().expect("ventana");
    wire_up(&window, &state);
    {
        let st = state.lock().unwrap();
        refresh_all(&window.as_weak(), &st);
        let (lo, hi) = st.selected_property.range();
        window.set_current_property_index(st.selected_property.index());
        window.set_current_value(st.evaluate_current(st.selected_property));
        window.set_current_unit(st.selected_property.unit().into());
        window.set_value_min(lo); window.set_value_max(hi);
    }
    let timer = Timer::default();
    let state_t = state.clone();
    let weak_t = window.as_weak();
    timer.start(TimerMode::Repeated, Duration::from_millis(16), move || {
        let mut st = state_t.lock().unwrap();
        if !st.is_playing { return; }
        let total = st.total_duration_us();
        if total <= 0 { return; }
        st.playhead_us = (st.playhead_us + 16_000) % total;
        refresh_all(&weak_t, &st);
    });
    window.run().expect("run");
}

fn wire_up(window: &EditorWindow, state: &Arc<Mutex<AppState>>) {
    #[cfg(not(target_os = "android"))]
    { let s = state.clone(); window.on_undo(move || { s.lock().unwrap().editor.undo(); }); }
    #[cfg(not(target_os = "android"))]
    { let s = state.clone(); window.on_redo(move || { s.lock().unwrap().editor.redo(); }); }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_play(move || {
            let mut st = s.lock().unwrap();
            st.is_playing = !st.is_playing;
            if let Some(w) = weak.upgrade() { w.set_is_playing(st.is_playing); }
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_skip_prev(move || {
            let mut st = s.lock().unwrap();
            st.playhead_us = (st.playhead_us - 1_000_000).max(0);
            refresh_all(&weak, &st);
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_skip_next(move || {
            let mut st = s.lock().unwrap();
            let total = st.total_duration_us().max(1);
            st.playhead_us = (st.playhead_us + 1_000_000) % total;
            refresh_all(&weak, &st);
        });
    }
    {
        let s = state.clone();
    #[cfg(not(target_os = "android"))]
        window.on_split(move || {
            let mut st = s.lock().unwrap();
            let clip_id_opt = st.editor.current().video_tracks().first()
                .and_then(|t| t.clips.first()).map(|c| c.id.clone());
            if let Some(clip_id) = clip_id_opt {
                let _ = st.editor.apply(&Command::SplitClip {
                    clip: clip_id,
                    at: Duration::from_micros(st.playhead_us.max(0) as u64),
                });
            }
        });
    }
    {
        let s = state.clone();
    #[cfg(not(target_os = "android"))]
        window.on_duplicate(move || {
            let mut st = s.lock().unwrap();
            let clip_id_opt = st.editor.current().video_tracks().first()
                .and_then(|t| t.clips.first()).map(|c| c.id.clone());
            if let Some(clip_id) = clip_id_opt {
                let _ = st.editor.apply(&Command::DuplicateClip { clip: clip_id });
            }
        });
    }
    {
        let s = state.clone();
    #[cfg(not(target_os = "android"))]
        window.on_export(move || {
            let st = s.lock().unwrap();
            let config = EncoderConfig::builder().build();
            let _ = st.editor.current().clone().render("output.mp4", config);
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_select_property(move |idx| {
            let mut st = s.lock().unwrap();
            let prop = AnimProperty::from_index(idx);
            st.selected_property = prop;
            st.selected_keyframe = None;
            let val = st.evaluate_current(prop);
            if let Some(w) = weak.upgrade() {
                w.set_current_property_index(idx);
                w.set_current_value(val);
                w.set_current_unit(prop.unit().into());
                let (lo, hi) = prop.range();
                w.set_value_min(lo); w.set_value_max(hi);
            }
            refresh_all(&weak, &st);
        });
    }
    {
        let weak = window.as_weak();
        window.on_set_value(move |v| {
            if let Some(w) = weak.upgrade() { w.set_current_value(v); }
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_add_keyframe(move || {
            let mut st = s.lock().unwrap();
            st.add_or_update_keyframe_at_playhead();
            refresh_all(&weak, &st);
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_delete_keyframe(move || {
            let mut st = s.lock().unwrap();
            st.delete_selected_keyframe();
            refresh_all(&weak, &st);
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_select_clip(move |id: slint::SharedString| {
            let mut st = s.lock().unwrap();
            st.selected_clip = Some(id.to_string());
            st.selected_keyframe = None;
            refresh_all(&weak, &st);
        });
    }
    {
        let s = state.clone(); let weak = window.as_weak();
        window.on_curve_pointer(move |kind, x, y| {
            let mut st = s.lock().unwrap();
            let prop = st.selected_property;
            let duration_us = match st.selected_clip_state() { Some(c) => c.duration_us, None => return };
            let clip_id = match st.selected_clip_id() { Some(id) => id, None => return };
            match kind {
                0 => {
                    let kfs_owned: Vec<Keyframe> = st.clips.iter()
                        .find(|c| c.id == clip_id).map(|c| c.keyframes.clone()).unwrap_or_default();
                    let hit = curve_editor::hit_test(x, y, &kfs_owned, prop,
                        st.selected_keyframe.as_deref(), duration_us, 0.08);
                    match hit {
                        curve_editor::HitResult::Handle { keyframe_id, kind } => {
                            st.drag_state = Some(DragState::Handle { id: keyframe_id, kind });
                        }
                        curve_editor::HitResult::Keyframe(id) => {
                            st.selected_keyframe = Some(id.clone());
                            st.drag_state = Some(DragState::Keyframe(id));
                        }
                        curve_editor::HitResult::Empty => st.drag_state = None,
                    }
                    st.pointer_down_x = x; st.pointer_down_y = y;
                }
                2 => {
                    if let Some(drag) = st.drag_state.clone() {
                        let kfs_owned: Vec<Keyframe> = st.clips.iter()
                            .find(|c| c.id == clip_id).map(|c| c.keyframes.clone()).unwrap_or_default();
                        match drag {
                            DragState::Keyframe(id) => {
                                let new_time = curve_editor::norm_x_to_time(x, duration_us);
                                let new_val = curve_editor::norm_y_to_value(y, prop);
                                if let Some(clip) = st.clips.iter_mut().find(|c| c.id == clip_id) {
                                    KeyframeEvaluator::move_kf(&mut clip.keyframes, &id, new_time, new_val);
                                }
                            }
                            DragState::Handle { id, kind } => {
                                let handle = curve_editor::compute_handle_from_drag(
                                    &id, kind, x, y, &kfs_owned, prop, duration_us);
                                if let Some(clip) = st.clips.iter_mut().find(|c| c.id == clip_id) {
                                    KeyframeEvaluator::set_handle(&mut clip.keyframes, &id, kind, handle);
                                }
                            }
                        }
                        st.sync_to_engine();
                    }
                }
                1 => {
                    let moved = ((x - st.pointer_down_x).powi(2)
                               + (y - st.pointer_down_y).powi(2)).sqrt();
                    let was_drag = st.drag_state.is_some();
                    if !was_drag && moved < 0.03 {
                        let kfs_owned: Vec<Keyframe> = st.clips.iter()
                            .find(|c| c.id == clip_id).map(|c| c.keyframes.clone()).unwrap_or_default();
                        let hit = curve_editor::hit_test(x, y, &kfs_owned, prop,
                            st.selected_keyframe.as_deref(), duration_us, 0.08);
                        if matches!(hit, curve_editor::HitResult::Empty) {
                            let new_time = curve_editor::norm_x_to_time(x, duration_us);
                            let new_val = curve_editor::norm_y_to_value(y, prop);
                            if let Some(clip) = st.clips.iter_mut().find(|c| c.id == clip_id) {
                                KeyframeEvaluator::upsert(&mut clip.keyframes, prop, new_time, new_val);
                            }
                            st.sync_to_engine();
                        }
                    }
                    st.drag_state = None;
                }
                _ => {}
            }
            refresh_all(&weak, &st);
        });
        // ---- Callbacks nuevos de la barra superior/inferior ----
        window.on_home(move || { println!("home"); });
        window.on_tool_audio(move || { println!("audio"); });
        window.on_tool_text(move || { println!("text"); });
        window.on_tool_blank(move || { println!("blank"); });
        window.on_tool_aspect(move || { println!("aspect"); });
    }

    // ---- NUEVA FUNCION: pick_file (escritorio) ----
    {
        let s = state.clone();
        let weak = window.as_weak();
        window.on_pick_cover(move || {
            #[cfg(not(target_os = "android"))]
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Video", &["mp4", "mov", "mkv", "webm"])
                    .add_filter("Imagen", &["jpg", "jpeg", "png", "webp"])
                    .pick_file()
                {
                    let path_str = path.to_string_lossy().to_string();
                    let mut st = s.lock().unwrap();
                    if let Err(e) = st.add_clip_from_path(&path_str) {
                        eprintln!("Error añadiendo clip: {e}");
                    }
                    drop(st);
                    if let Some(w) = weak.upgrade() {
                        let st = s.lock().unwrap();
                        refresh_all(&w.as_weak(), &st);
                    }
                }
            }
            #[cfg(target_os = "android")]
            {
                eprintln!("📁 File picker en Android: pendiente de integrar SAF");
            }
        });
    }
}

#[cfg(target_os = "android")]
impl AppState {
    fn sync_to_engine(&mut self) {
        // Stub: en Android no hay motor avio aún
    }
}

#[cfg(target_os = "android")]
fn start_editor() {
    let timeline = Timeline::builder()
        .canvas(1920, 1080).frame_rate(30.0)
        .video_track(vec![])
        .build().expect("timeline inválido");
    let state = Arc::new(Mutex::new(AppState::new(timeline)));
    let window = EditorWindow::new().expect("ventana");
    wire_up(&window, &state);
    {
        let st = state.lock().unwrap();
        refresh_all(&window.as_weak(), &st);
        window.set_current_property_index(st.selected_property.index());
        window.set_current_value(st.evaluate_current(st.selected_property));
        window.set_current_unit(st.selected_property.unit().into());
        let (lo, hi) = st.selected_property.range();
        window.set_value_min(lo); window.set_value_max(hi);
    }
    window.run().expect("run");
}
