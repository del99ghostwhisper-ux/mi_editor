// src/thumbnail.rs
use std::path::{Path, PathBuf};
use std::process::Command;

/// Extrae un frame del video en `time_sec` y lo guarda como imagen en `output_path`.
/// Usa `-ss` ANTES de `-i` (búsqueda rápida por keyframe), así es casi instantáneo.
pub fn extract_frame(
    video_path: &str,
    time_sec: f64,
    output_path: &str,
    width: u32,
) -> Result<(), String> {
    if !Path::new(video_path).exists() {
        return Err(format!("Video no encontrado: {}", video_path));
    }
    if let Some(parent) = Path::new(output_path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear carpeta: {e}"))?;
    }

    let vf = format!("scale={}:-1", width);
    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-loglevel", "error",
            "-ss", &format!("{:.3}", time_sec.max(0.0)),
            "-i", video_path,
            "-frames:v", "1",
            "-q:v", "2",
            "-vf", &vf,
            output_path,
        ])
        .output()
        .map_err(|e| format!("No se pudo ejecutar ffmpeg: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg falló: {}", stderr.trim()));
    }
    Ok(())
}

/// Busca un video de prueba en carpetas estándar de Android.
pub fn find_test_video() -> Option<String> {
    let dirs = [
        "/sdcard/Movies",
        "/sdcard/Download",
        "/sdcard/DCIM/Camera",
        "/storage/emulated/0/Movies",
        "/storage/emulated/0/Download",
    ];
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if matches!(ext.to_lowercase().as_str(), "mp4" | "mov" | "mkv" | "webm") {
                        return Some(path.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    None
}

/// Devuelve la carpeta privada de la app para guardar portadas.
pub fn cover_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        PathBuf::from("/data/data/com.tuapp.mieditor/files/covers")
    }
    #[cfg(not(target_os = "android"))]
    {
        PathBuf::from("./covers")
    }
}

pub fn cover_final_path() -> PathBuf {
    cover_dir().join("cover.png")
}

pub fn cover_temp_preview_path() -> PathBuf {
    cover_dir().join("preview.png")
}
