// Moddey - The Agile Manx PDF Engine
// Core Tauri application logic

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};
use tauri_plugin_cli::CliExt;

// Application state to store the current PDF file path
#[derive(Default)]
pub struct AppState {
    current_file: Arc<Mutex<Option<PathBuf>>>,
    startup_file: Arc<Mutex<Option<String>>>,
}

// Result type for PDF validation
#[derive(serde::Serialize)]
pub struct ValidationResult {
    valid: bool,
    error: Option<String>,
    page_count: Option<u32>,
}

/// Validates if a file is a readable PDF
#[tauri::command]
fn validate_pdf_file(file_path: String) -> ValidationResult {
    let path = PathBuf::from(&file_path);

    // Check if file exists
    if !path.exists() {
        return ValidationResult {
            valid: false,
            error: Some(format!("File does not exist: {}", file_path)),
            page_count: None,
        };
    }

    // Check if it's a file (not a directory)
    if !path.is_file() {
        return ValidationResult {
            valid: false,
            error: Some(format!("Path is not a file: {}", file_path)),
            page_count: None,
        };
    }

    // Try to load the PDF with lopdf
    match lopdf::Document::load(&path) {
        Ok(doc) => {
            let page_count = doc.get_pages().len() as u32;
            ValidationResult {
                valid: true,
                error: None,
                page_count: Some(page_count),
            }
        }
        Err(e) => ValidationResult {
            valid: false,
            error: Some(format!("Invalid PDF file: {}", e)),
            page_count: None,
        },
    }
}

/// Opens a file picker dialog and returns the selected file path
#[tauri::command]
async fn open_file_picker(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let file_path = app
        .dialog()
        .file()
        .add_filter("PDF Files", &["pdf"])
        .blocking_pick_file();

    match file_path {
        Some(path) => {
            if let Some(path_str) = path.as_path() {
                Ok(Some(path_str.to_string_lossy().to_string()))
            } else {
                Ok(None)
            }
        }
        None => Ok(None),
    }
}

/// Gets the startup file path if one was provided via CLI
#[tauri::command]
fn get_startup_file(state: State<AppState>) -> Option<String> {
    state.startup_file.lock().unwrap().clone()
}

/// Sets the current file being viewed
#[tauri::command]
fn set_current_file(file_path: String, state: State<AppState>) {
    let path = PathBuf::from(file_path);
    *state.current_file.lock().unwrap() = Some(path);
}

/// Gets the current file being viewed
#[tauri::command]
fn get_current_file(state: State<AppState>) -> Option<String> {
    state
        .current_file
        .lock()
        .unwrap()
        .as_ref()
        .map(|p| p.to_string_lossy().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState::default();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_cli::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .setup(|app| {
            // Handle CLI arguments
            match app.cli().matches() {
                Ok(matches) => {
                    if let Some(file_arg) = matches.args.get("file") {
                        if let Some(file_path) = file_arg.value.as_str() {
                            // Store the startup file in app state
                            let state: State<AppState> = app.state();
                            *state.startup_file.lock().unwrap() = Some(file_path.to_string());
                        }
                    }
                }
                Err(_) => {
                    // No CLI arguments provided, which is fine
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            validate_pdf_file,
            open_file_picker,
            get_startup_file,
            set_current_file,
            get_current_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
