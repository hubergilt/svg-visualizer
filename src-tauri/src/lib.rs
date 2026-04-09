mod recent;
mod svg_meta;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

// ── Types ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Clone)]
pub struct FilePayload {
    pub path:     String,
    pub content:  String,
    pub view_box: Option<String>,
    pub width:    Option<String>,
    pub height:   Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct FileResult {
    pub ok:    Option<FilePayload>,
    pub error: Option<String>,
}

struct CliFiles(Vec<String>);

// ── Helper ────────────────────────────────────────────────────────────────────

fn read_svg_file(path: String) -> FileResult {
    match std::fs::read_to_string(&path) {
        Ok(content) => {
            let meta = svg_meta::extract(&content);
            FileResult {
                ok: Some(FilePayload {
                    path, content,
                    view_box: meta.view_box,
                    width:    meta.width,
                    height:   meta.height,
                }),
                error: None,
            }
        }
        Err(e) => {
            FileResult { ok: None, error: Some(e.to_string()) }
        }
    }
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
fn read_svgs(paths: Vec<String>) -> Vec<FileResult> {
    paths.into_iter().map(read_svg_file).collect()
}

/// Open native file-chooser dialog.
/// Results are emitted as a 'files-picked' event (avoids async/channel complexity).
#[tauri::command]
fn pick_files(app: AppHandle) {
    let app2 = app.clone();
    app.dialog()
        .file()
        .set_title("Open SVG Files")
        .add_filter("SVG Files", &["svg"])
        .pick_files(move |response| {
            let paths: Vec<String> = response
                .unwrap_or_default()
                .into_iter()
                .filter_map(|fp| {
                    // into_path() converts FilePath to PathBuf (works for local files)
                    match fp.into_path() {
                        Ok(p) => Some(p.to_string_lossy().into_owned()),
                        Err(e) => {
                            None
                        }
                    }
                })
                .filter(|p| p.ends_with(".svg"))
                .collect();
            if let Err(e) = app2.emit("files-picked", &paths) {
            }
        });
}

/// Open native save dialog for PNG export.
/// Result is emitted as a 'save-path-picked' event.
#[tauri::command]
fn pick_save_path(app: AppHandle, suggested: String) {
    let app2 = app.clone();
    app.dialog()
        .file()
        .set_title("Export as PNG")
        .set_file_name(&suggested)
        .add_filter("PNG Image", &["png"])
        .save_file(move |response| {
            let path = response
                .and_then(|fp| {
                    fp.into_path().ok().map(|p| p.to_string_lossy().into_owned())
                })
                .unwrap_or_default();
            app2.emit("save-path-picked", &path).ok();
        });
}

#[tauri::command]
fn save_png(path: String, data_base64: String) -> Result<(), String> {
    let bytes = base64_decode(&data_base64)
        .map_err(|e| format!("base64: {e}"))?;
    std::fs::write(&path, bytes)
        .map_err(|e| format!("write: {e}"))
}

#[tauri::command]
fn reveal_in_folder(path: String) {
    let dir = std::path::Path::new(&path)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(path);
    std::process::Command::new("xdg-open").arg(&dir).spawn().ok();
}

#[tauri::command]
fn add_recent(path: String, app: AppHandle) -> Vec<String> {
    let mut rf = recent::RecentFiles::load(&app);
    rf.add(&path);
    rf.save(&app);
    rf.list().to_vec()
}

#[tauri::command]
fn get_cli_files(app: AppHandle) -> Vec<String> {
    let files = app.state::<CliFiles>().0.clone();
    files
}

#[tauri::command]
fn get_recents(app: AppHandle) -> Vec<String> {
    recent::RecentFiles::load(&app).list().to_vec()
}

// ── App setup ─────────────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Collect CLI SVG file arguments.
    // Skip argv[0] (binary name) and any "--" separators injected by cargo/tauri.
    let raw_args: Vec<String> = std::env::args().collect();

    let cli_files: Vec<String> = raw_args
        .into_iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))  // skip flags like --no-default-features
        .filter(|a| a.ends_with(".svg"))
        .filter_map(|a| {
            let p = std::path::Path::new(&a);
            if p.exists() {
                p.canonicalize()
                    .ok()
                    .map(|c| c.to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();


    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(CliFiles(cli_files))
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_svgs,
            pick_files,
            pick_save_path,
            save_png,
            reveal_in_folder,
            add_recent,
            get_cli_files,
            get_recents,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ── Base64 decoder ────────────────────────────────────────────────────────────

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut table = [0xffu8; 256];
    for (i, &b) in alphabet.iter().enumerate() { table[b as usize] = i as u8; }
    let input: Vec<u8> = input.bytes()
        .filter(|&b| !matches!(b, b'\n' | b'\r' | b' ')).collect();
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for b in input {
        if b == b'=' { break; }
        let v = table[b as usize];
        if v == 0xff { return Err(format!("invalid char: {b}")); }
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Ok(out)
}
