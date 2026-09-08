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

## Phase 1: Core PDF Rendering ✅ (Completed)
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
  - [x] `get_pdf_bytes` - Load PDF into memory
- [x] CLI argument handling for desktop integration
- [x] Metadata extraction and editing
- [x] PDF decryption support

### Frontend (Svelte)
- [x] Basic file loading UI with dual launch modes:
  - [x] CLI launch with file argument
  - [x] Naked launch with file picker modal
- [x] Early file validation in app lifecycle
- [x] Error handling with user-friendly modals
- [x] File information display (path, page count)
- [x] Install and configure `pdfjs-dist`
- [x] Create PDF viewer component
- [x] Implement `pdf.js` initialization in Svelte `onMount`
- [x] PDF navigation (next/previous page, zoom, rotation)
- [x] Advanced view controls (fit modes, fullscreen, print)
- [x] Metadata viewer/editor sidebar
- [x] Encryption/decryption panel
- [x] File management controls (open, close)
- [x] Keyboard shortcuts

**Goal**: Open and view a PDF file with advanced navigation controls. ✅ **ACHIEVED**

---

## Phase 2: Document Editing & Management
*Multi-page document manipulation*

### Core Features
- [ ] Page operations:
  - [ ] Extract pages to new PDF
  - [ ] Delete pages
  - [ ] Reorder pages (drag-and-drop)
  - [ ] Rotate individual pages
  - [ ] Multi-document splicing (merge multiple PDFs)
- [ ] Bookmark support:
  - [ ] View existing bookmarks
  - [ ] Create/edit bookmarks
  - [ ] Bookmark navigation
  - [ ] Export/import bookmark structure
- [ ] Watermarking system:
  - [ ] Text watermarks
  - [ ] Image watermarks
  - [ ] Position and opacity control
  - [ ] Batch watermarking

### UI/UX
- [ ] Thumbnail sidebar for page overview
- [ ] Drag-and-drop page reordering
- [ ] Page grid view for multi-select operations
- [ ] Bookmark panel in sidebar
- [ ] Visual feedback for page operations
- [ ] Undo/redo for document edits

### Performance
- [ ] Async operations with `tokio::spawn`
- [ ] Progress events for heavy operations
- [ ] Implement TanStack Query for state management
- [ ] Memory optimization for large documents

**Goal**: Powerful document manipulation for medical records and reports.

---

## Phase 3: Text & Search Features
*Interactive text handling*

### Core Features
- [ ] Text selection:
  - [ ] Select text with mouse/keyboard
  - [ ] Copy selected text to clipboard
  - [ ] Text highlighting from selection
  - [ ] Multi-column text handling
- [ ] Text search:
  - [ ] Find text in current document
  - [ ] Find next/previous occurrence
  - [ ] Case-sensitive/insensitive search
  - [ ] Regular expression support
  - [ ] Highlight all matches
  - [ ] Search results panel
- [ ] Form filling support:
  - [ ] Detect PDF form fields
  - [ ] Fill text fields
  - [ ] Check boxes and radio buttons
  - [ ] Dropdown menus
  - [ ] Signature fields
  - [ ] Save filled forms
  - [ ] Form field validation

### UI/UX
- [ ] Text selection cursor
- [ ] Search bar with results counter
- [ ] Form field highlighting
- [ ] Tab navigation between form fields
- [ ] Auto-complete for common form values
- [ ] Form templates library

### Technical
- [ ] PDF text extraction optimization
- [ ] Form field parsing and rendering
- [ ] Form data serialization

**Goal**: Efficient text interaction and form processing for clinical documentation.

---

## Phase 4: OCR & Scanning
*Document digitization and text recognition*

### Scanning Features
- [ ] Scanner integration:
  - [ ] Detect available scanners (SANE on Linux, TWAIN on Windows)
  - [ ] Scan from flatbed
  - [ ] Scan from ADF (Automatic Document Feeder)
  - [ ] Multi-page scanning
  - [ ] Scanner settings (DPI, color mode, paper size)
- [ ] Scan-to-PDF workflow:
  - [ ] Preview scanned images
  - [ ] Auto-crop and deskew
  - [ ] Image enhancement (brightness, contrast)
  - [ ] Direct PDF creation from scanner

### OCR Features
- [ ] OCR engine integration (Tesseract):
  - [ ] Whole document OCR
  - [ ] Regional OCR (user-selected areas)
  - [ ] Language selection
  - [ ] OCR quality settings
- [ ] OCR results handling:
  - [ ] Searchable PDF creation (text layer over image)
  - [ ] Extract text to clipboard
  - [ ] Confidence indicators
  - [ ] Manual correction interface
- [ ] Batch OCR:
  - [ ] Process multiple documents
  - [ ] Queue management
  - [ ] Progress tracking

### UI/UX
- [ ] Scanner selection dialog
- [ ] Scan settings panel
- [ ] OCR region selector tool
- [ ] OCR progress indicator
- [ ] Text correction interface
- [ ] Language selection dropdown

### Technical
- [ ] SANE library integration (Linux)
- [ ] TWAIN library integration (Windows)
- [ ] Tesseract OCR bindings
- [ ] Image preprocessing pipeline
- [ ] OCR result caching

**Goal**: Transform paper documents into searchable, editable PDFs.

---

## Phase 5: Security & Redaction
*Document protection and sensitive information handling*

### Redaction Features
- [ ] True redaction (permanent removal):
  - [ ] Select area to redact with rectangle tool
  - [ ] Text-based redaction (select text to redact)
  - [ ] Pattern-based redaction:
    - [ ] Regex pattern matching (SSN, credit cards, etc.)
    - [ ] Auto-detect PII (names, addresses, phone numbers)
    - [ ] Custom pattern definitions
  - [ ] Find similar redaction:
    - [ ] "Redact all similar" function
    - [ ] Visual similarity matching
    - [ ] Contextual redaction
  - [ ] Redaction preview before applying
  - [ ] Apply redactions permanently (remove underlying content)
- [ ] Redaction marks:
  - [ ] Customizable redaction color
  - [ ] Redaction reason codes
  - [ ] Redaction log/audit trail

### Encryption & Permissions
- [ ] PDF encryption:
  - [ ] User password (open protection)
  - [ ] Owner password (permissions protection)
  - [ ] Encryption strength (128-bit, 256-bit AES)
  - [ ] Batch encryption
- [ ] Permission controls:
  - [ ] Disable printing
  - [ ] Disable content copying
  - [ ] Disable editing
  - [ ] Disable form filling
  - [ ] Disable page extraction
  - [ ] Disable commenting
- [ ] Policy enforcement:
  - [ ] Policy templates (e.g., "Clinical Confidential")
  - [ ] Apply policies to document batches
  - [ ] Policy compliance checking

### Digital Signing
- [ ] Certificate management:
  - [ ] Import/create digital certificates
  - [ ] Certificate store integration (system keychain)
  - [ ] View certificate details
- [ ] Document signing:
  - [ ] Visible signature placement
  - [ ] Invisible signatures
  - [ ] Timestamp server integration
  - [ ] Signature appearance customization
  - [ ] Multiple signature support
- [ ] Signature validation:
  - [ ] Verify existing signatures
  - [ ] Check certificate validity
  - [ ] Display signature chain
  - [ ] Detect document modifications after signing

### UI/UX
- [ ] Redaction toolbar with pattern library
- [ ] Security settings panel
- [ ] Certificate manager dialog
- [ ] Signature placement interface
- [ ] Visual indicators for protected documents
- [ ] Permission status display

### Technical
- [ ] PDF content stream parsing for redaction
- [ ] Cryptographic operations (OpenSSL/RustCrypto)
- [ ] X.509 certificate handling
- [ ] PKCS#7/CMS signature support
- [ ] Secure memory handling for keys

**Goal**: Enterprise-grade document security for medical and financial use.

---

## Phase 6: Document Sanitization & Comparison
*Privacy protection and change tracking*

### Sanitization Features
- [ ] Metadata removal:
  - [ ] Remove author, title, subject, keywords
  - [ ] Remove creation/modification dates
  - [ ] Remove application metadata
  - [ ] Remove custom properties
  - [ ] Preview metadata before removal
- [ ] Content sanitization:
  - [ ] Remove hidden layers
  - [ ] Remove embedded files/attachments
  - [ ] Remove comments and annotations
  - [ ] Remove JavaScript
  - [ ] Remove form fields (flatten)
  - [ ] Optimize object streams
  - [ ] Remove unused objects
- [ ] Sanitization profiles:
  - [ ] Quick sanitize (common PII)
  - [ ] Full sanitize (maximum privacy)
  - [ ] Custom profiles
  - [ ] Batch sanitization
- [ ] Sanitization report:
  - [ ] List of removed items
  - [ ] Before/after file size comparison
  - [ ] Verification that content is truly removed

### Document Comparison
- [ ] Version diff features:
  - [ ] Compare two PDF versions
  - [ ] Text-based diff (show added/removed/changed text)
  - [ ] Visual diff (highlight graphical changes)
  - [ ] Side-by-side comparison view
  - [ ] Detect moved content
- [ ] Change detection:
  - [ ] Highlight changes in contracts
  - [ ] Track modifications in clinical letters
  - [ ] Change summary report
  - [ ] Export diff to separate document
- [ ] Comparison modes:
  - [ ] Text-only comparison (faster)
  - [ ] Full visual comparison (more accurate)
  - [ ] Ignore formatting changes
  - [ ] Ignore metadata changes

### UI/UX
- [ ] Sanitization wizard
- [ ] Item-by-item sanitization review
- [ ] Comparison viewer (split-screen)
- [ ] Change highlighting colors
- [ ] Navigation between changes
- [ ] Diff export options

### Technical
- [ ] PDF object tree analysis
- [ ] Deep content inspection
- [ ] Diff algorithm implementation (Myers, Hunt-McIlroy)
- [ ] Visual diff using image comparison
- [ ] Secure deletion verification

**Goal**: Protect privacy and track critical document changes.

---

## Phase 7: Professional Polish
*Production-ready refinement*

### Security & Privacy
- [ ] Audit file system access scope
- [ ] Implement secure temporary file handling
- [ ] PII protection warnings
- [ ] Secure deletion of temporary files
- [ ] Memory sanitization for sensitive operations
- [ ] Audit logging for security operations

### UI/UX Refinement
- [ ] Consider Tailwind CSS + Shadcn/ui (if needed)
- [ ] Enhanced dark mode
- [ ] Responsive layout optimization
- [ ] Accessibility (WCAG AA) compliance
- [ ] Keyboard shortcuts for all operations
- [ ] Context menus
- [ ] Drag-and-drop file loading
- [ ] Multi-window support

### Quality & Testing
- [ ] Comprehensive error handling
- [ ] Logging system (Tauri Action Logger)
- [ ] Unit tests for Rust PDF operations
- [ ] Frontend component testing
- [ ] End-to-end testing
- [ ] Performance profiling and optimization
- [ ] Memory leak detection
- [ ] Fuzz testing for PDF parsing

### Performance
- [ ] Lazy loading for large documents
- [ ] Thumbnail generation optimization
- [ ] Background processing for heavy operations
- [ ] Resource usage monitoring
- [ ] Startup time optimization

### Documentation
- [ ] User manual/help system
- [ ] In-app tooltips and onboarding
- [ ] API documentation for Rust commands
- [ ] Contributing guidelines
- [ ] Security best practices guide
- [ ] Video tutorials

### Packaging & Distribution
- [ ] Windows installer (MSI/NSIS)
- [ ] macOS DMG with code signing
- [ ] Linux packages (AppImage, .deb, .rpm)
- [ ] Auto-update mechanism
- [ ] Crash reporting system

**Goal**: Production-quality application ready for professional deployment.

---

## Phase 8: Advanced Features (Future)
*Post-MVP enhancements*

### Potential Features
- [ ] Advanced search (full-text across multiple documents)
- [ ] Custom plugins/extensions system
- [ ] Reporting and analytics for document processing
- [ ] Print-to-PDF virtual printer
- [ ] Cloud storage integration (optional, with strict privacy controls)
- [ ] Collaborative annotation (local network only)
- [ ] Document templates library
- [ ] Macro/automation system for repetitive tasks
- [ ] Integration with practice management systems
- [ ] Export to other formats (Word, HTML, images)

---

## Success Metrics

### Performance Targets
- Launch time: < 2 seconds
- PDF load time: < 1 second for typical 50-page document
- Page navigation: < 100ms
- OCR speed: ~1 page per second (300 DPI)
- Memory usage: < 200MB for typical workload
- Redaction application: < 5 seconds for 100 redactions

### Quality Targets
- Zero data loss on crashes (auto-save)
- 100% WCAG AA accessibility compliance
- Full support for PDF 1.7 standard
- Test coverage: > 80% for critical paths
- Security audit: Pass penetration testing
- Redaction verification: 100% content removal guarantee

### Security Targets
- All cryptographic operations use industry-standard algorithms
- No temporary files with sensitive content left on disk
- Memory cleared after processing sensitive data
- Digital signatures meet eIDAS/PDF/A-3 standards
- Encryption meets healthcare compliance standards (HIPAA-equivalent)

---

## Technology Dependencies

### New Dependencies by Phase

**Phase 2:**
- No new major dependencies

**Phase 3:**
- `pdf-extract` or similar for text extraction optimization

**Phase 4:**
- `sane-rs` (Linux scanner support)
- `twain-rs` or Windows API for TWAIN (Windows scanner support)
- `tesseract-rs` (OCR engine bindings)
- `image` crate for image processing

**Phase 5:**
- `ring` or `openssl` for cryptography
- `x509-parser` for certificate handling
- `cms` (Cryptographic Message Syntax) for signatures

**Phase 6:**
- `similar` or `diff` crate for text comparison
- `image-compare` for visual diffs

**Phase 7:**
- Testing frameworks (`cargo test`, Playwright)
- Logging (`tracing`, `sentry`)

---

## Notes

- This roadmap is flexible and will evolve based on feedback and real-world usage
- Focus remains on the "slippy" (fast, smooth) user experience
- Local-first architecture is a core principle that will not change
- Security and privacy are paramount for medical/financial document handling
- Each phase builds upon previous phases
- Phases can be developed in parallel where dependencies allow
- User feedback will prioritize feature development within phases
