// Moddey - The Agile Manx PDF Engine
// Core Tauri application logic

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};
use tauri_plugin_cli::CliExt;

// Application state to store the current PDF file path and bytes
#[derive(Default)]
pub struct AppState {
    current_file: Arc<Mutex<Option<PathBuf>>>,
    startup_file: Arc<Mutex<Option<String>>>,
    pdf_bytes: Arc<Mutex<Option<Vec<u8>>>>,
}

// Result type for PDF validation
#[derive(serde::Serialize)]
pub struct ValidationResult {
    valid: bool,
    error: Option<String>,
    page_count: Option<u32>,
}

// PDF Metadata structure
#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
pub struct PdfMetadata {
    title: Option<String>,
    author: Option<String>,
    subject: Option<String>,
    keywords: Option<String>,
    creator: Option<String>,
    producer: Option<String>,
    creation_date: Option<String>,
    modification_date: Option<String>,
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

/// Sets the current file being viewed and loads PDF bytes into memory
#[tauri::command]
fn set_current_file(file_path: String, state: State<AppState>) -> Result<(), String> {
    let path = PathBuf::from(&file_path);

    // Read PDF file into memory
    let pdf_bytes = std::fs::read(&path).map_err(|e| format!("Failed to read PDF file: {}", e))?;

    // Update state
    *state.current_file.lock().unwrap() = Some(path);
    *state.pdf_bytes.lock().unwrap() = Some(pdf_bytes);

    Ok(())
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

/// Gets the PDF bytes for the current file
#[tauri::command]
fn get_pdf_bytes(state: State<AppState>) -> Result<Vec<u8>, String> {
    let pdf_bytes_guard = state.pdf_bytes.lock().unwrap();
    pdf_bytes_guard
        .clone()
        .ok_or_else(|| "No PDF file loaded".to_string())
}

/// Exits the application
#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

/// Helper function to convert lopdf Object to String
fn object_to_string(obj: &lopdf::Object) -> Option<String> {
    match obj {
        lopdf::Object::String(bytes, _) => String::from_utf8(bytes.clone()).ok(),
        lopdf::Object::Name(name) => Some(String::from_utf8_lossy(name).to_string()),
        _ => None,
    }
}

/// Gets PDF metadata from the current file
#[tauri::command]
fn get_pdf_metadata(state: State<AppState>) -> Result<PdfMetadata, String> {
    let current_file = state
        .current_file
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "No PDF file loaded".to_string())?;

    let doc = lopdf::Document::load(&current_file)
        .map_err(|e| format!("Failed to load PDF for metadata: {}", e))?;

    let mut metadata = PdfMetadata::default();

    // Try to get the Info dictionary
    if let Ok(info_id) = doc.trailer.get(b"Info") {
        if let Ok(info_ref) = info_id.as_reference() {
            if let Ok(info_obj) = doc.get_object(info_ref) {
                if let lopdf::Object::Dictionary(dict) = info_obj {
                    if let Ok(obj) = dict.get(b"Title") {
                        metadata.title = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"Author") {
                        metadata.author = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"Subject") {
                        metadata.subject = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"Keywords") {
                        metadata.keywords = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"Creator") {
                        metadata.creator = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"Producer") {
                        metadata.producer = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"CreationDate") {
                        metadata.creation_date = object_to_string(obj);
                    }
                    if let Ok(obj) = dict.get(b"ModDate") {
                        metadata.modification_date = object_to_string(obj);
                    }
                }
            }
        }
    }

    Ok(metadata)
}

/// Updates PDF metadata and saves to a new file or overwrites the current file
#[tauri::command]
fn update_pdf_metadata(
    metadata: PdfMetadata,
    output_path: Option<String>,
    state: State<AppState>,
) -> Result<String, String> {
    let current_file = state
        .current_file
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "No PDF file loaded".to_string())?;

    let mut doc = lopdf::Document::load(&current_file)
        .map_err(|e| format!("Failed to load PDF for metadata update: {}", e))?;

    // Create or update the Info dictionary
    let mut info_dict = lopdf::Dictionary::new();

    if let Some(title) = metadata.title {
        info_dict.set("Title", lopdf::Object::String(title.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(author) = metadata.author {
        info_dict.set("Author", lopdf::Object::String(author.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(subject) = metadata.subject {
        info_dict.set("Subject", lopdf::Object::String(subject.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(keywords) = metadata.keywords {
        info_dict.set("Keywords", lopdf::Object::String(keywords.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(creator) = metadata.creator {
        info_dict.set("Creator", lopdf::Object::String(creator.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(producer) = metadata.producer {
        info_dict.set("Producer", lopdf::Object::String(producer.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(creation_date) = metadata.creation_date {
        info_dict.set("CreationDate", lopdf::Object::String(creation_date.into_bytes(), lopdf::StringFormat::Literal));
    }
    if let Some(modification_date) = metadata.modification_date {
        info_dict.set("ModDate", lopdf::Object::String(modification_date.into_bytes(), lopdf::StringFormat::Literal));
    }

    // Add the Info dictionary to the document
    let info_id = doc.add_object(lopdf::Object::Dictionary(info_dict));
    doc.trailer.set("Info", lopdf::Object::Reference(info_id));

    // Determine output path
    let save_path = output_path.unwrap_or_else(|| current_file.to_string_lossy().to_string());

    // Save the document
    doc.save(&save_path)
        .map_err(|e| format!("Failed to save PDF with updated metadata: {}", e))?;

    // If we saved to the same file, reload the bytes
    if save_path == current_file.to_string_lossy().to_string() {
        let pdf_bytes = std::fs::read(&current_file)
            .map_err(|e| format!("Failed to reload PDF bytes: {}", e))?;
        *state.pdf_bytes.lock().unwrap() = Some(pdf_bytes);
    }

    Ok(save_path)
}

// Encryption info structure
#[derive(serde::Serialize)]
pub struct EncryptionInfo {
    is_encrypted: bool,
    encryption_method: Option<String>,
}

/// Checks if the current PDF is encrypted
#[tauri::command]
fn check_pdf_encryption(state: State<AppState>) -> Result<EncryptionInfo, String> {
    let current_file = state
        .current_file
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "No PDF file loaded".to_string())?;

    let doc = lopdf::Document::load(&current_file)
        .map_err(|e| format!("Failed to load PDF: {}", e))?;

    let is_encrypted = doc.is_encrypted();

    Ok(EncryptionInfo {
        is_encrypted,
        encryption_method: if is_encrypted {
            Some("Standard PDF Encryption".to_string())
        } else {
            None
        },
    })
}

/// Decrypts a PDF with the given password and saves to output path
#[tauri::command]
fn decrypt_pdf(
    password: String,
    output_path: Option<String>,
    state: State<AppState>,
) -> Result<String, String> {
    let current_file = state
        .current_file
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "No PDF file loaded".to_string())?;

    let mut doc = lopdf::Document::load(&current_file)
        .map_err(|e| format!("Failed to load PDF: {}", e))?;

    // Try to decrypt with password
    doc.decrypt(&password)
        .map_err(|e| format!("Failed to decrypt PDF (wrong password?): {}", e))?;

    // Determine output path
    let save_path = output_path.unwrap_or_else(|| {
        let path_str = current_file.to_string_lossy().to_string();
        if let Some(pos) = path_str.rfind('.') {
            format!("{}_decrypted.pdf", &path_str[..pos])
        } else {
            format!("{}_decrypted.pdf", path_str)
        }
    });

    // Save decrypted document
    doc.save(&save_path)
        .map_err(|e| format!("Failed to save decrypted PDF: {}", e))?;

    Ok(save_path)
}

/// Encrypts a PDF with the given password and saves to output path
/// Note: PDF encryption with lopdf requires additional setup and is currently not fully implemented
#[tauri::command]
fn encrypt_pdf(
    _user_password: String,
    _owner_password: Option<String>,
    _output_path: Option<String>,
    _state: State<AppState>,
) -> Result<String, String> {
    // TODO: Implement PDF encryption
    // The lopdf library's encryption API is complex and requires:
    // 1. Setting up encryption dictionary
    // 2. Generating encryption keys
    // 3. Encrypting streams and strings in the document
    //
    // For now, we return a not-implemented error.
    // Consider using an external tool like qpdf for encryption in the meantime.

    Err("PDF encryption is not yet implemented. Please use an external tool like qpdf or pdftk for encryption.".to_string())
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

            // Get the main window and set up close handler
            if let Some(window) = app.get_webview_window("main") {
                // Handle window close event - ensure app exits
                window.on_window_event(|event| {
                    if let tauri::WindowEvent::CloseRequested { .. } = event {
                        // Window is being closed, allow it and exit the app
                        std::process::exit(0);
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            validate_pdf_file,
            open_file_picker,
            get_startup_file,
            set_current_file,
            get_current_file,
            get_pdf_bytes,
            get_pdf_metadata,
            update_pdf_metadata,
            check_pdf_encryption,
            decrypt_pdf,
            encrypt_pdf,
            exit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
