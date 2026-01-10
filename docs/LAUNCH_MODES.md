# Moddey Launch Modes

Moddey supports two distinct launch modes to accommodate different workflows.

## Launch Mode 1: CLI Argument (Desktop Integration)

Launch the application with a file path as a command-line argument:

```bash
moddey-pdf /path/to/document.pdf
```

### Behavior

1. **Early Validation**: The PDF file is validated immediately on startup
2. **Fast Failure**: If the file is invalid or doesn't exist, an error modal is displayed
3. **No Wasted Resources**: Application initialization stops if the file can't be loaded
4. **Error Feedback**: Clear error messages explain what went wrong
5. **Recovery Option**: User can select a different file via "Try Again" button

### Desktop Integration

This mode enables Moddey to be set as the default PDF handler in your desktop environment. Users can:
- Double-click PDF files in file managers
- Use "Open With" context menu options
- Drag-and-drop PDF files onto the Moddey icon

### Example Usage

```bash
# Development mode
WEBKIT_DISABLE_COMPOSITING_MODE=1 cargo run --manifest-path src-tauri/Cargo.toml -- /path/to/file.pdf

# Production binary
./moddey-pdf ~/Documents/invoice.pdf
```

---

## Launch Mode 2: Naked Launch (Interactive Selection)

Launch the application without any arguments:

```bash
moddey-pdf
```

### Behavior

1. **File Picker Modal**: A modal dialog appears immediately on startup
2. **Native Dialog**: Uses the system's native file picker with PDF filter
3. **Validation After Selection**: Selected file is validated before proceeding
4. **User Control**: User can cancel to quit the application
5. **No File, No Load**: Application won't proceed without a valid PDF

### User Experience

- Clean, focused modal dialog
- Clear call-to-action buttons
- Option to quit if no file is needed
- Immediate feedback on file selection

---

## Error Handling

Both launch modes implement robust error handling:

### Validation Checks

1. **File Existence**: Verifies the file path exists on disk
2. **File Type**: Ensures the path points to a file, not a directory
3. **PDF Structure**: Uses `lopdf` to validate PDF structure
4. **Page Count**: Extracts and displays the number of pages

### Error Messages

- `File does not exist: {path}` - File path is invalid
- `Path is not a file: {path}` - Path points to a directory
- `Invalid PDF file: {error}` - PDF structure is corrupted or malformed

### User Options

**When a file fails validation:**
- **Try Again**: Opens file picker to select a different file
- **Cancel/Close**: Closes the error modal
  - If a file is already loaded: Returns to the viewer
  - If no file is loaded: Shows file picker again

**When user cancels file picker:**
- **With file loaded**: Returns to viewer (allows switching files)
- **Without file loaded**: Quits the application

---

## Technical Implementation

### Backend (Rust)

Located in `src-tauri/src/lib.rs`:

- `validate_pdf_file(file_path: String)` - Validates PDF structure
- `open_file_picker()` - Opens native file dialog with PDF filter
- `get_startup_file()` - Returns CLI argument if provided
- `set_current_file(file_path: String)` - Stores current PDF in app state
- `get_current_file()` - Retrieves current PDF from app state

### Frontend (Svelte)

Located in `src/routes/+page.svelte`:

- **onMount**: Checks for startup file and validates immediately
- **FilePickerModal**: Interactive file selection component
- **ErrorModal**: User-friendly error display with retry option
- **State Management**: Tracks loading, error, and current file states

### Configuration

CLI arguments are configured in `src-tauri/tauri.conf.json`:

```json
{
  "plugins": {
    "cli": {
      "description": "Moddey - The Agile Manx PDF Engine",
      "args": [
        {
          "name": "file",
          "index": 1,
          "takesValue": true
        }
      ]
    }
  }
}
```

---

## Future Enhancements

- **Recent Files**: Remember recently opened PDFs
- **Drag-and-Drop**: Support dropping files onto the window
- **Multiple Files**: Allow opening multiple PDFs in tabs
- **File Watching**: Auto-reload when file changes on disk
- **Command Palette**: Quick file switching via keyboard shortcuts
