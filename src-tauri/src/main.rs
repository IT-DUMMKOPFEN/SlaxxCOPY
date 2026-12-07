// SlaxxCOPY – write disk images to SD cards and create images from SD cards.
// Done by IT-DUMMKOPFEN – GPL-3.0-or-later
#![allow(clippy::too_many_arguments)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device;
mod engine;
mod image;

use engine::{JobError, JobResult, Progress};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter, State};

#[derive(Default)]
struct AppState {
    busy: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

#[derive(Serialize, Clone)]
struct Done {
    ok: bool,
    cancelled: bool,
    /// "CODE|detail"
    error: Option<String>,
    mode: &'static str,
    bytes: u64,
    bad: usize,
    verified: bool,
    secs: f64,
    output: Option<String>,
}

#[tauri::command]
fn list_drives() -> Result<Vec<device::Drive>, String> {
    device::list()
}

#[tauri::command]
fn image_info(path: String) -> Result<image::ImageInfo, String> {
    image::info(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn platform() -> &'static str {
    std::env::consts::OS
}

#[tauri::command]
fn cancel_job(state: State<AppState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

/// CI smoke test: the frontend calls this once it has started.
#[tauri::command]
fn smoke_done(app: AppHandle, ok: bool, info: String) {
    if let Ok(p) = std::env::var("SLAXX_SMOKE") {
        let _ = std::fs::write(p, serde_json::json!({ "ok": ok, "info": info }).to_string());
        app.exit(if ok { 0 } else { 1 });
    }
}

fn emitter(app: &AppHandle) -> impl Fn(Progress) + '_ {
    move |p: Progress| {
        let _ = app.emit("copy-progress", p);
    }
}

/// Runs a job in its own thread and reports the result with a "copy-done" event.
fn spawn_job(
    app: AppHandle,
    state: &AppState,
    mode: &'static str,
    job: impl FnOnce(&AppHandle, &AtomicBool) -> JobResult<(u64, usize, bool, Option<String>)> + Send + 'static,
) -> Result<(), String> {
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("E_BUSY|".into());
    }
    state.cancel.store(false, Ordering::SeqCst);
    let busy = state.busy.clone();
    let cancel = state.cancel.clone();
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let res = job(&app, &cancel);
        let secs = t0.elapsed().as_secs_f64();
        let done = match res {
            Ok((bytes, bad, verified, output)) => Done { ok: bad == 0, cancelled: false, error: None, mode, bytes, bad, verified, secs, output },
            Err(e) => Done {
                ok: false,
                cancelled: e.code == "E_CANCELLED",
                error: Some(e.to_string()),
                mode,
                bytes: 0,
                bad: 0,
                verified: false,
                secs,
                output: None,
            },
        };
        busy.store(false, Ordering::SeqCst);
        let _ = app.emit("copy-done", done);
    });
    Ok(())
}

fn prepare(app: &AppHandle) {
    let _ = app.emit("copy-progress", Progress { phase: "prepare", done: 0, total: 0, speed: 0.0, eta: -1.0, bad: vec![] });
}

#[tauri::command]
fn start_write(app: AppHandle, state: State<AppState>, image: String, drive: String, verify: bool, eject: bool) -> Result<(), String> {
    spawn_job(app, &state, "write", move |app, cancel| {
        let emit = emitter(app);
        let info = image::info(&image)?;
        let drv = device::find(&drive)?;
        if drv.read_only {
            return Err(JobError::new("E_READONLY", &drv.path));
        }
        if let Some(s) = info.size {
            if s > drv.size {
                return Err(JobError::new("E_TOO_SMALL", format!("{s} > {}", drv.size)));
            }
        }
        prepare(app);
        let mut dev = device::open(&drv, true)?;
        let pos = Arc::new(AtomicU64::new(0));
        let p2 = pos.clone();
        let sector = dev.sector;
        let written = image::with_reader(&image, pos.clone(), |r| {
            engine::write_image(r, &|| p2.load(Ordering::Relaxed), info.file_size, &mut dev.file, drv.size, sector, cancel, &emit)
        })?;
        let mut bad = 0;
        if verify {
            engine::drop_cache(&dev.file);
            bad = image::with_reader(&image, pos, |r| engine::verify(r, written, &mut dev.file, sector, cancel, &emit))?;
        }
        let _ = app.emit("copy-progress", Progress { phase: "finish", done: 0, total: 0, speed: 0.0, eta: -1.0, bad: vec![] });
        device::finish(&drv, dev, eject && bad == 0);
        Ok((written, bad, verify, None))
    })
}

#[tauri::command]
fn start_read(
    app: AppHandle,
    state: State<AppState>,
    drive: String,
    output: String,
    compress: String,
    used_only: bool,
    verify: bool,
    eject: bool,
) -> Result<(), String> {
    spawn_job(app, &state, "read", move |app, cancel| {
        let emit = emitter(app);
        let drv = device::find(&drive)?;
        // never write the image onto the card we are reading
        let out_path = std::path::Path::new(&output);
        for m in &drv.mounts {
            if m != "/" && out_path.starts_with(m) {
                return Err(JobError::new("E_OUT_ON_DRIVE", m));
            }
        }
        prepare(app);
        let mut dev = device::open(&drv, false)?;
        let sector = dev.sector;
        let len = if used_only {
            engine::partition_end(&mut dev.file, drv.size, sector as u64).unwrap_or(drv.size)
        } else {
            drv.size
        };
        let mut out = image::Output::create(&output, &compress)?;
        let res = engine::read_device(&mut dev.file, len, &mut out, cancel, &emit).and_then(|_| out.finish());
        if let Err(e) = res {
            let _ = std::fs::remove_file(&output);
            return Err(e);
        }
        let mut bad = 0;
        if verify {
            bad = image::with_reader(&output, Arc::new(AtomicU64::new(0)), |r| engine::verify(r, len, &mut dev.file, sector, cancel, &emit))?;
        }
        let _ = app.emit("copy-progress", Progress { phase: "finish", done: 0, total: 0, speed: 0.0, eta: -1.0, bad: vec![] });
        device::finish(&drv, dev, eject);
        Ok((len, bad, verify, Some(output)))
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![list_drives, image_info, platform, cancel_job, smoke_done, start_write, start_read])
        .run(tauri::generate_context!())
        .expect("error while running SlaxxCOPY");
}
