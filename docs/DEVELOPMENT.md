# Development Guide

## Setup

### Prerequisites

- **Rust** (latest stable): Install via [rustup](https://rustup.rs/)
- **Bun**: Install via [bun.sh](https://bun.sh/)
- **System Dependencies**: Follow [Tauri prerequisites](https://tauri.app/v2/guides/prerequisites/)

### Initial Setup

```bash
# Clone the repository
git clone https://github.com/Stainless5166/moddey-pdf.git
cd moddey-pdf

# Install dependencies
bun install
```

---

## Development

### Run in Development Mode

```bash
# Without file argument (opens file picker)
bun run tauri:dev

# With file argument
bun run tauri:dev /path/to/file.pdf
```

**Note**: The `tauri:dev` script includes `WEBKIT_DISABLE_COMPOSITING_MODE=1` for i3/tiling window manager compatibility.

### Frontend Only

```bash
# Start Vite dev server
bun run dev

# Type check
bun run check

# Type check in watch mode
bun run check:watch

# Build frontend
bun run build
```

### Backend Only

```bash
cd src-tauri

# Build
cargo build

# Run tests
cargo test

# Format code
cargo fmt

# Lint with clippy
cargo clippy -- -D warnings
```

---

## Code Quality

### Before Committing

Run these commands to ensure your code passes CI:

```bash
# Format Rust code
cargo fmt --manifest-path src-tauri/Cargo.toml

# Check Rust lints
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings

# Type check frontend
bun run check

# Build everything
bun run build
```

### CI Checks

GitHub Actions automatically runs on PRs to `main`:

- **Frontend Build**: Type checking and production build
- **Backend Build**: Formatting, Clippy lints, and compilation

The workflow is defined in `.github/workflows/ci.yml`.

---

## Styling

### Tailwind CSS v4

Tailwind is configured and ready to use. Import it via the root layout:

```svelte
<!-- src/routes/+layout.svelte -->
<script lang="ts">
  import '../app.css';
</script>
```

The Tailwind import is in `src/app.css`:

```css
@import "tailwindcss";
```

You can now use Tailwind utility classes in any component:

```svelte
<div class="flex items-center justify-center p-4 bg-blue-500 text-white">
  Hello Moddey!
</div>
```

---

## Project Structure

```
moddey-pdf/
├── src/                          # Frontend (SvelteKit)
│   ├── lib/
│   │   ├── components/          # Svelte components
│   │   └── tauri-commands.ts   # Type-safe Tauri command wrappers
│   ├── routes/
│   │   ├── +layout.svelte      # Root layout (imports Tailwind)
│   │   ├── +layout.ts          # Layout config (SSR: false)
│   │   └── +page.svelte        # Main page
│   └── app.css                 # Tailwind imports
├── src-tauri/                   # Backend (Rust/Tauri)
│   ├── src/
│   │   ├── lib.rs              # Application logic & Tauri commands
│   │   └── main.rs             # Entry point
│   ├── Cargo.toml              # Rust dependencies
│   └── tauri.conf.json         # Tauri configuration
├── .github/
│   ├── workflows/
│   │   └── ci.yml              # CI workflow
│   ├── ISSUE_TEMPLATE/         # Issue templates
│   └── pull_request_template.md
├── docs/                        # Documentation
├── static/                      # Static assets
└── build/                       # Frontend build output (gitignored)
```

---

## Common Issues

### Blank/Grey Window on i3

If you're using i3 or another tiling window manager, always use:

```bash
bun run tauri:dev  # This includes the WEBKIT fix
```

Or manually set the environment variable:

```bash
WEBKIT_DISABLE_COMPOSITING_MODE=1 bun run tauri dev
```

### Port 1420 Already in Use

Kill any stray Vite processes:

```bash
lsof -ti:1420 | xargs kill -9
```

### GTK Warnings

GTK warnings like "Failed to load module" are normal on Linux and can be safely ignored.

---

## Testing

### Manual Testing

Test both launch modes:

1. **Naked launch**: `bun run tauri:dev`
2. **CLI launch**: `bun run tauri:dev /path/to/test.pdf`
3. **Invalid file**: `bun run tauri:dev /path/to/fake.pdf`

### Creating Test PDFs

```bash
# Create a valid test PDF
mkdir -p /tmp/moddey-test
magick -size 612x792 xc:white -gravity center -pointsize 48 \
  -annotate +0+0 'Test PDF' /tmp/moddey-test/test.pdf

# Create an invalid file
echo "Not a PDF" > /tmp/moddey-test/fake.pdf
```

---

## Contributing

1. Create a feature branch from `main`
2. Make your changes
3. Run code quality checks (see above)
4. Open a pull request using the PR template
5. Wait for CI to pass

See [CONTRIBUTING.md](../CONTRIBUTING.md) for detailed guidelines.
