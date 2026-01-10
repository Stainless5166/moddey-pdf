# Moddey Development TODO

Current actionable tasks organized by priority and phase.

## Immediate Tasks (Phase 0 - Foundation) ✅ COMPLETED

### Documentation & Setup
- [x] Add repository URL to package.json
- [x] Create .gitignore entries for PDF test files
- [x] Set up issue templates (Bug Report & Feature Request)
- [x] Add GitHub Actions for CI (frontend & backend checks)
- [x] Create pull request template

### Environment & Dependencies
- [x] Install front-end dependencies:
  ```bash
  bun add pdfjs-dist fabric lucide-svelte @tanstack/svelte-query
  ```
- [x] Install Rust dependencies:
  ```bash
  cargo add --manifest-path src-tauri/Cargo.toml lopdf tokio serde_json
  ```
- [x] Configure Tailwind CSS v4

### Code Structure
- [x] Remove template boilerplate code (none found - already clean)
- [x] Verify builds work (frontend and backend)

---

## Phase 1 Tasks (Core PDF Rendering)

### Backend - Custom URI Scheme
- [ ] Register custom `pdf-data://` protocol in main.rs
- [ ] Implement protocol handler to serve PDF bytes
- [ ] Create managed state for current PDF document
- [ ] Add error handling for protocol requests

### Backend - PDF Loading
- [ ] Create `load_pdf` Tauri command
- [ ] Implement PDF file reading with `lopdf`
- [ ] Store PDF in app state (RwLock)
- [ ] Return PDF metadata (page count, size) to frontend

### Backend - Basic Commands
- [ ] `get_pdf_info` - Return document metadata
- [ ] `load_pdf_from_path` - Load PDF file
- [ ] `get_page_count` - Return number of pages
- [ ] `close_pdf` - Clear current document from state

### Frontend - PDF Viewer Setup
- [ ] Install pdfjs-dist: `bun add pdfjs-dist`
- [ ] Create `PDFViewer.svelte` component
- [ ] Initialize pdf.js in component `onMount`
- [ ] Set up worker for pdf.js (required for performance)
- [ ] Configure pdf.js to use custom URI scheme

### Frontend - Basic UI
- [ ] File picker component
- [ ] PDF canvas rendering
- [ ] Loading state indicator
- [ ] Error message display
- [ ] Page navigation controls (prev/next)
- [ ] Current page / total pages display
- [ ] Zoom controls (+/- buttons)

### Integration & Testing
- [ ] Test PDF loading via custom URI scheme
- [ ] Verify memory cleanup when switching documents
- [ ] Test with various PDF sizes (small, medium, large)
- [ ] Test error scenarios (invalid file, corrupted PDF)

---

## Phase 2 Tasks (Annotation Layer)

### Frontend - Fabric.js Setup
- [ ] Install fabric: `bun add fabric`
- [ ] Create annotation layer component
- [ ] Overlay transparent Fabric canvas on pdf.js canvas
- [ ] Sync canvas dimensions with PDF viewport
- [ ] Handle zoom/pan synchronization

### Annotation Tools
- [ ] Implement freehand drawing tool
- [ ] Implement text annotation tool
- [ ] Implement rectangle/highlight tool
- [ ] Tool palette UI component
- [ ] Color picker for annotations
- [ ] Stroke width selector

### Backend - Annotation Persistence
- [ ] Create `save_annotations` command
- [ ] Convert Fabric.js coordinates to PDF coordinates
- [ ] Use `lopdf` to write annotations to PDF
- [ ] Implement annotation serialization/deserialization
- [ ] Save modified PDF (new file or overwrite)

### Integration
- [ ] Annotation data format (frontend ↔ backend)
- [ ] Trigger PDF refresh after saving
- [ ] Preserve annotations when navigating pages
- [ ] Undo/redo functionality for annotations

---

## Quick Wins (Can be done anytime)

### Developer Experience
- [ ] Add Rust clippy configuration
- [ ] Set up pre-commit hooks (optional)
- [ ] Add VS Code workspace settings
- [ ] Create debug launch configurations

### Code Quality
- [ ] Add TypeScript strict mode checks
- [ ] Configure Svelte linting
- [ ] Add basic Rust unit tests
- [ ] Set up CI/CD pipeline (GitHub Actions)

### Documentation
- [ ] Add inline code comments for complex logic
- [ ] Document Tauri command API
- [ ] Create architecture diagram
- [ ] Add troubleshooting section to README

---

## Future Tasks (Backlog)

### Performance
- [ ] Implement lazy loading for large PDFs
- [ ] Add caching strategy with TanStack Query
- [ ] Profile and optimize rendering performance
- [ ] Implement virtual scrolling for thumbnails

### Features
- [ ] Page thumbnail sidebar
- [ ] Search functionality
- [ ] Keyboard shortcuts
- [ ] Recent files list
- [ ] Drag-and-drop file loading

### Polish
- [ ] Custom window decorations
- [ ] Splash screen
- [ ] App icon and branding
- [ ] About dialog
- [ ] Settings panel

---

## Blockers & Decisions Needed

*Track any blockers or decisions that need to be made*

- [ ] Decide on annotation format (JSON schema for Fabric.js objects)
- [ ] Choose strategy for file saving (overwrite, new file, user prompt)
- [ ] Decide on auto-save vs. manual save behavior

---

## Notes

- Keep tasks small and focused (< 4 hours each)
- Mark tasks as completed with `[x]` when done
- Add new tasks as they are discovered
- Move completed sections to an archive document when phase is finished
- Reference specific files with `file_path:line_number` format for context

## Current Sprint Focus

**Sprint Goal**: Complete Phase 0 foundation and begin Phase 1 core PDF rendering

**Priority Tasks** (Do these first):
1. Set up project structure (directories and base files)
2. Install core dependencies (pdfjs-dist, lopdf)
3. Implement custom URI scheme in Rust
4. Create basic PDF viewer component
5. Test end-to-end PDF loading
