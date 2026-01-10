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

## Project Status

This project is in **initial setup phase**. See [Roadmap.md](./Roadmap.md) and [todo.md](./todo.md) for planned features and current development tasks.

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

## License

Apache 2.0 - Professional, patent-safe, and encourages wide adoption while protecting from legal friction.

## Name Origin

**Moddey** (Manx for "dog") - A faithful assistant for your document workflow, inspired by the Moddey Dhoo of Manx folklore.
