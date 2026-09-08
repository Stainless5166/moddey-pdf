# Moddey
*The Agile Manx PDF Engine*

**Moddey** is a high-performance, minimalist desktop utility designed to handle the heavy lifting of medical and financial document processing. Built on the **Tauri** framework and powered by a **Rust** backend, it provides the speed of native code with a refined, modern interface.

Developed specifically for the rigors of private medicine, **Moddey** streamlines the transition between raw data and professional documentation. Whether you are manipulating complex billing records, annotating patient charts, or merging operational reports, Moddey offers a "slippy," frictionless workflow that respects the sensitivity of your data and the value of your time.

It isn't just a viewer; it's a faithful, local-first companion for your document lifecycle—fast, secure, and distinctly Manx.

## Technology Stack

### Backend (Rust/Tauri)
- **Tauri v2**: Modern, lightweight desktop application framework
- **lopdf**: Low-level PDF manipulation (editing objects, merging, deleting pages)
- **pdf-writer**: High-performance PDF generation
- **tokio**: Asynchronous runtime for responsive operations

### Frontend (Svelte/TypeScript)
- **SvelteKit**: Compiled, high-performance frontend framework
- **pdf.js**: Industry-standard PDF rendering engine
- **Fabric.js**: Canvas-based annotation layer for editing
- **TanStack Query**: State management and caching for Rust-frontend bridge
- **Lucide**: Clean, consistent iconography
- **Tailwind CSS + Shadcn/ui**: Professional, accessible UI components

### Architecture Highlights
- **Custom URI Scheme**: Direct PDF streaming from Rust to frontend without IPC overhead
- **Stateful Backend, Stateless Frontend**: Rust manages PDF state; frontend purely displays
- **Local-First**: All processing happens on-device for maximum data security
- **Zero Network Dependencies**: Perfect for handling sensitive medical/financial data

## Features

### PDF Viewing
- **High-quality rendering** with PDF.js
- **Dual view modes:**
  - Single-page mode (traditional)
  - Infinite scroll mode (continuous multi-page view)
- **Thumbnail sidebar** with page previews and navigation
- **Page navigation:**
  - Previous/next buttons
  - Direct page number input
  - Thumbnail click navigation
  - Scroll-based page tracking (infinite mode)
- **Zoom controls:**
  - Zoom in/out (0.25x to 5x)
  - Multiple fit modes (fit to width, fit to page, actual size)
  - Live zoom percentage display
- **Rotation controls** (clockwise/counterclockwise)
- **Fullscreen mode**
- **Print support**
- **Keyboard shortcuts:**
  - Ctrl+O (open file)
  - Ctrl+W (close/exit)

### Document Management
- **Dual launch modes:**
  - Standalone app with file picker
  - CLI launch with file path argument
- **File management controls:**
  - Open new file
  - Close/exit application
  - Filename display in toolbar
- **Proper window lifecycle:**
  - Clean exit on window close
  - Application terminates when display is killed

### Metadata Management
- **View PDF metadata:**
  - Title, author, subject, keywords
  - Creator, producer
  - Creation and modification dates
- **Edit and update metadata fields**
- **Save changes back to PDF file**
- **Collapsible sidebar panel**

### Encryption & Security
- **Check PDF encryption status**
- **Decrypt password-protected PDFs**
- **Encryption interface** (backend placeholder for future implementation)
- **Save decrypted files** with custom output paths

### User Interface
- **Clean, modern interface** with dark mode support
- **Multiple sidebars:**
  - Thumbnail sidebar (left)
  - Tools sidebar (right) - metadata and encryption
- **Responsive toolbar** with intuitive controls
- **View mode toggles:**
  - Single page / infinite scroll
  - Show/hide thumbnails
  - Show/hide tools sidebar
- **Visual feedback:**
  - Active page highlighting in thumbnails
  - Page numbers in infinite scroll mode
  - Loading states and error handling

## Project Status

**Phase 1 Complete!** ✅ The application now has full PDF viewing capabilities with advanced controls, metadata editing, and encryption tools.

**Upcoming Development:**
- **Phase 2:** Document editing & management (page operations, bookmarks, merging)
- **Phase 3:** Text selection, search, and form filling
- **Phase 4:** OCR and scanner integration
- **Phase 5:** Advanced security, redaction, and digital signing
- **Phase 6:** Document sanitization and version comparison
- **Phase 7:** Professional polish and testing
- **Phase 8:** Advanced features and integrations

See the comprehensive [Roadmap.md](./Roadmap.md) for detailed feature planning.

## Development

### Prerequisites
- **Rust** (latest stable): Install via [rustup](https://rustup.rs/)
- **Bun**: Install via [bun.sh](https://bun.sh/)
- **System Dependencies**: Follow [Tauri prerequisites](https://tauri.app/v2/guides/prerequisites/)

### Setup
```bash
# Clone and install dependencies
git clone <repository-url>
cd moddey-pdf
bun install

# Run in development mode
bun run tauri:dev  # Recommended for Linux/i3 users
# or
bun run tauri dev

# Build for production
bun run tauri build
```

### Common Commands
```bash
# Frontend only
bun run dev              # Start Vite dev server
bun run build            # Build frontend
bun run check            # Type check with svelte-check

# Full app
bun run tauri:dev        # Run with i3 compatibility
bun run tauri build      # Build production app

# Backend only
cd src-tauri
cargo build              # Build Rust backend
cargo test               # Run tests
cargo clippy             # Lint Rust code
```

## Linux/i3 Compatibility

If you're using i3 or another tiling window manager, use the `tauri:dev` script which includes the required environment variable for proper rendering:

```bash
bun run tauri:dev
```

See [CLAUDE.md](./CLAUDE.md) for technical details.

## Name Origin

**Moddey** (Manx for "dog") - A faithful assistant for your document workflow, inspired by the Moddey Dhoo of Manx folklore.
