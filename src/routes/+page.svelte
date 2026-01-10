<script lang="ts">
	// Moddey - The Agile Manx PDF Engine
	// Main application page

	import { onMount } from 'svelte';
	import {
		getStartupFile,
		validatePdfFile,
		setCurrentFile,
		getPdfBytes,
		exitApp
	} from '$lib/tauri-commands';
	import FilePickerModal from '$lib/components/FilePickerModal.svelte';
	import ErrorModal from '$lib/components/ErrorModal.svelte';
	import PDFViewer from '$lib/components/PDFViewer.svelte';

	let isLoading = $state(true);
	let showFilePicker = $state(false);
	let errorMessage = $state<string | null>(null);
	let currentFile = $state<string | null>(null);
	let pageCount = $state<number | null>(null);
	let pdfBytes = $state<Uint8Array | null>(null);

	async function handleFileSelection(filePath: string) {
		isLoading = true;
		showFilePicker = false;
		errorMessage = null;

		try {
			const result = await validatePdfFile(filePath);

			if (result.valid) {
				currentFile = filePath;
				pageCount = result.page_count;
				await setCurrentFile(filePath);

				// Load PDF bytes for rendering
				const bytes = await getPdfBytes();
				pdfBytes = bytes;

				console.log('PDF loaded successfully:', filePath, `(${result.page_count} pages)`);
			} else {
				errorMessage = result.error || 'Invalid PDF file';
				showFilePicker = true;
			}
		} catch (error) {
			errorMessage = `Failed to load PDF: ${error}`;
			showFilePicker = true;
		} finally {
			isLoading = false;
		}
	}

	function handleErrorClose() {
		errorMessage = null;
		if (!currentFile) {
			// If no file is loaded, show the picker again
			showFilePicker = true;
		}
	}

	function handleErrorRetry() {
		errorMessage = null;
		showFilePicker = true;
	}

	onMount(async () => {
		try {
			// Check if a file was provided via CLI argument
			const startupFile = await getStartupFile();

			if (startupFile) {
				// Validate the CLI-provided file immediately
				await handleFileSelection(startupFile);
			} else {
				// No CLI argument, show the file picker
				showFilePicker = true;
				isLoading = false;
			}
		} catch (error) {
			console.error('Startup error:', error);
			errorMessage = `Failed to initialize: ${error}`;
			isLoading = false;
			showFilePicker = true;
		}
	});

	function openFileDialog() {
		showFilePicker = true;
	}

	async function handleClose() {
		try {
			await exitApp();
		} catch (error) {
			console.error('Failed to exit app:', error);
			// Fallback to window.close()
			window.close();
		}
	}

	function getFileName(path: string | null): string | undefined {
		if (!path) return undefined;
		const parts = path.split(/[/\\]/);
		return parts[parts.length - 1];
	}
</script>

<main>
	{#if isLoading}
		<div class="container">
			<h1>Moddey</h1>
			<p class="status">Loading PDF...</p>
		</div>
	{:else if currentFile && pdfBytes && pageCount}
		<PDFViewer
			{pdfBytes}
			{pageCount}
			fileName={getFileName(currentFile)}
			onOpenFile={openFileDialog}
			onClose={handleClose}
		/>
	{:else}
		<div class="container">
			<h1>Moddey</h1>
			<p class="status">No file loaded</p>
			<button class="open-file-btn" onclick={openFileDialog}>Open PDF File</button>
		</div>
	{/if}
</main>

{#if showFilePicker}
	<FilePickerModal
		onFileSelected={handleFileSelection}
		onClose={async () => {
			showFilePicker = false;
			if (!currentFile) {
				// If no file is loaded and user cancels, close the app
				await handleClose();
			}
		}}
	/>
{/if}

{#if errorMessage}
	<ErrorModal
		title="Error Loading PDF"
		message={errorMessage}
		onClose={handleErrorClose}
		onRetry={currentFile ? undefined : handleErrorRetry}
	/>
{/if}

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen-Sans, Ubuntu, Cantarell, "Helvetica Neue", sans-serif;
    background-color: #fafafa;
    color: #333;
  }

  @media (prefers-color-scheme: dark) {
    :global(body) {
      background-color: #1a1a1a;
      color: #f0f0f0;
    }
  }

  main {
    display: flex;
    justify-content: center;
    align-items: center;
    min-height: 100vh;
  }

  .container {
    text-align: center;
    padding: 2rem;
  }

  h1 {
    font-size: 3rem;
    margin: 0 0 0.5rem 0;
    font-weight: 700;
  }

  .status {
    font-size: 0.9rem;
    color: #999;
    margin-bottom: 1.5rem;
  }

  @media (prefers-color-scheme: dark) {
    .status {
      color: #666;
    }
  }

  .open-file-btn {
    padding: 0.75rem 1.5rem;
    background: #007aff;
    color: white;
    border: none;
    border-radius: 6px;
    font-size: 1rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
  }

  .open-file-btn:hover {
    background: #0066cc;
    transform: translateY(-1px);
    box-shadow: 0 2px 8px rgba(0, 122, 255, 0.3);
  }

  @media (prefers-color-scheme: dark) {
    .open-file-btn {
      background: #0066cc;
    }

    .open-file-btn:hover {
      background: #0055aa;
    }
  }
</style>
