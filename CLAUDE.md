# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Tauri v2 desktop application with a SvelteKit frontend. The application combines Rust (backend/native) with Svelte 5 + TypeScript (frontend) using Vite as the build tool.

## Architecture

**Frontend (SvelteKit in SPA mode)**
- Located in `src/` directory
- Uses `@sveltejs/adapter-static` with `fallback: "index.html"` to operate as a Single Page Application (SPA mode)
- Tauri does not support Node.js-based SSR, so the app runs entirely client-side
- Uses Svelte 5 with TypeScript
- Dev server runs on port 1420 (required by Tauri, strictPort enabled)

**Backend (Rust/Tauri)**
- Located in `src-tauri/` directory
- Main application logic in `src-tauri/src/lib.rs`
- Entry point in `src-tauri/src/main.rs` (calls `moddey_pdf_lib::run()`)
- Uses Tauri v2 with the opener plugin for system integrations
- Tauri commands are defined with `#[tauri::command]` macro and registered in `invoke_handler`

**Build Configuration**
- Frontend build outputs to `build/` directory (configured in `tauri.conf.json` as `frontendDist`)
- `vite.config.js` is specifically tailored for Tauri development (fixed port, clearScreen disabled, ignores `src-tauri` in watch mode)

## Development Commands

**Frontend Development**
```bash
bun run dev              # Start Vite dev server (runs on port 1420)
bun run build            # Build SvelteKit frontend for production
bun run preview          # Preview production build
bun run check            # Run svelte-check for type checking
bun run check:watch      # Run svelte-check in watch mode
```

**Tauri Development**
```bash
bun run tauri:dev        # Run Tauri app with i3 compatibility (recommended on Linux)
bun run tauri dev        # Run full Tauri app in development (may need WEBKIT_DISABLE_COMPOSITING_MODE=1 on i3)
bun run tauri build      # Build production application for current platform
```

**Backend (Rust)**
```bash
cd src-tauri
cargo build              # Build Rust backend
cargo test               # Run Rust tests
cargo clippy             # Lint Rust code
```

## Key Technical Details

- **Package Manager**: This project uses Bun (see `bun.lock`). Use `bun install` for dependencies.
- **Tauri Configuration**: `src-tauri/tauri.conf.json` contains app metadata, build commands, and window configuration
- **Before Dev/Build**: Tauri automatically runs `bun run dev` (dev) or `bun run build` (production) before starting
- **TypeScript**: Frontend uses TypeScript with strict type checking via `svelte-check`
- **Rust Crate Name**: The library is named `moddey_pdf_lib` (note underscore, not hyphen) to avoid Windows naming conflicts

## Linux/i3 Window Manager Compatibility

**IMPORTANT**: This app requires software rendering when running on i3 (tiling window manager) due to WebKit GBM buffer issues.

```bash
# Recommended: Use the convenience script
bun run tauri:dev

# Or set the environment variable manually
WEBKIT_DISABLE_COMPOSITING_MODE=1 bun run tauri dev
```

Without this environment variable, the window will appear as a grey/blank screen. This is a known issue with hardware acceleration in WebKit on tiling window managers.

## Frontend-Backend Communication

Frontend calls Rust commands using Tauri's `invoke` API:
```typescript
import { invoke } from '@tauri-apps/api/core';
await invoke('greet', { name: 'World' });
```

Rust commands are defined in `src-tauri/src/lib.rs` with the `#[tauri::command]` macro and must be registered in the `invoke_handler`.
