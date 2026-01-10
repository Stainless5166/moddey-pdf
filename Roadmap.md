# Moddey Development Roadmap

This roadmap outlines the development phases for Moddey, the Agile Manx PDF Engine.

## Phase 0: Foundation ✅ (Completed)
*Establishing the core infrastructure*

- [x] Project initialization with Tauri + SvelteKit
- [x] Basic development environment setup
- [x] Initial documentation (README, CLAUDE.md)
- [x] Core dependencies installation
  - [x] Frontend: pdfjs-dist, fabric, lucide-svelte, @tanstack/svelte-query
  - [x] Backend: lopdf, tokio, serde_json
- [x] Verified builds (both frontend and backend)

**Goal**: Working Tauri app with Svelte frontend that launches successfully. ✅ **ACHIEVED**

---

## Phase 1: Core PDF Rendering (Current)
*The "Minimum Viable Viewer"*

### Backend (Rust)
- [x] Set up `lopdf` integration
- [x] Implement basic PDF file loading and validation
- [x] Implement managed state with `Mutex`
- [x] Basic Tauri commands for PDF operations:
  - [x] `validate_pdf_file` - Validates PDF structure and extracts page count
  - [x] `open_file_picker` - Native file dialog with PDF filter
  - [x] `get_startup_file` - Retrieves CLI argument
  - [x] `set_current_file` / `get_current_file` - State management
- [x] CLI argument handling for desktop integration
- [ ] Create custom URI scheme protocol (`pdf-data://`) - Deferred to Phase 1.1

### Frontend (Svelte)
- [x] Basic file loading UI with dual launch modes:
  - [x] CLI launch with file argument
  - [x] Naked launch with file picker modal
- [x] Early file validation in app lifecycle
- [x] Error handling with user-friendly modals
- [x] File information display (path, page count)
- [ ] Install and configure `pdfjs-dist`
- [ ] Create PDF viewer component
- [ ] Implement `pdf.js` initialization in Svelte `onMount`
- [ ] PDF navigation (next/previous page, zoom)

### Integration
- [ ] Connect frontend to custom URI scheme
- [ ] Implement PDF reload mechanism
- [ ] Basic error handling and loading states

### UI/UX

- [ ] Install `Shadcn/ui` components
- [ ] Implement Tailwind CSS styling
- [ ] `Lucide` icon integration
- [ ] Dark mode support

**Goal**: Open and view a PDF file with basic navigation controls.



---

## Phase 2: Editing Document Features
### Core Features
- [ ] Multi-page document handling
- [ ] Page operations:
  - [ ] Extract pages
  - [ ] Delete pages
  - [ ] Reorder pages
  - [ ] Merge multiple PDFs
- [ ] Watermarking system

### UI/UX
- [ ] Thumbnail sidebar for page overview
- [ ] Drag-and-drop page reordering
- [ ] Search within PDF text
- [ ] Metadata viewer/editor panel

### Performance
- [ ] Async operations with `tokio::spawn`
- [ ] Progress events for heavy operations
- [ ] Implement TanStack Query for state management
- [ ] Memory optimization for large medical records

**Goal**: Handle complex multi-page medical documents efficiently.

---

## Phase 4: Enhanced Tools
*Targeted features for financial document processing*

### Features
- [ ] Line item highlighting and extraction
- [ ] OCR integration (if needed for scanned documents)
- [ ] Batch processing multiple billing documents
- [ ] Export annotations to structured data (JSON/CSV)
- [ ] Template system for common billing forms

### UI
- [ ] Batch processing queue
- [ ] Keyboard shortcuts (`Tinykeys` integration)
- [ ] Quick actions toolbar
- [ ] Recent documents list

**Goal**: Streamline billing document workflows with batch operations.

---

## Phase 5: Professional Polish
*Production-ready refinement*

### Security & Privacy
- [ ] Audit file system access scope
- [ ] Implement secure temporary file handling
- [ ] PII protection warnings
- [ ] Secure deletion of temporary files

### UI/UX
- [ ] Install `Shadcn/ui` components
- [ ] Implement Tailwind CSS styling
- [ ] `Lucide` icon integration
- [ ] Dark mode support
- [ ] Responsive layout optimization
- [ ] Accessibility (WCAG) compliance

### Quality
- [ ] Comprehensive error handling
- [ ] Logging system (Tauri Action Logger)
- [ ] Unit tests for Rust PDF operations
- [ ] Frontend component testing
- [ ] End-to-end testing
- [ ] Performance profiling and optimization

### Documentation
- [ ] User manual/help system
- [ ] In-app tooltips and onboarding
- [ ] API documentation for Rust commands
- [ ] Contributing guidelines

**Goal**: Production-quality application ready for private medicine deployment.

---

## Phase 6: Advanced Features (Future)
*Post-MVP enhancements*

### Potential Features
- [ ] PDF form filling
- [ ] Advanced search (full-text across multiple documents)
- [ ] Document comparison (diff between versions)
- [ ] Cloud storage integration (optional, with strict privacy controls)
- [ ] Custom plugins/extensions system
- [ ] Reporting and analytics for document processing

### Integration
- [ ] Print-to-PDF virtual printer

---

## Success Metrics

### Performance Targets
- Launch time: < 2 seconds
- PDF load time: < 1 second for typical 50-page document
- Annotation responsiveness: < 16ms (60 FPS)
- Memory usage: < 200MB for typical workload

### Quality Targets
- Zero data loss on crashes (auto-save)
- 100% WCAG AA accessibility compliance
- Full support for PDF 1.7 standard
- Test coverage: > 80% for critical paths

---

## Notes

- This roadmap is flexible and will evolve based on feedback and real-world usage
- Focus remains on the "slippy" (fast, smooth) user experience
- Local-first architecture is a core principle that will not change
