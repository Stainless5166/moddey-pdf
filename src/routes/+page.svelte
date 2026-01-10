<script lang="ts">
	// Moddey - The Agile Manx PDF Engine
	// Main application page

	import { onMount } from 'svelte';
	import { getStartupFile, validatePdfFile, setCurrentFile } from '$lib/tauri-commands';
	import FilePickerModal from '$lib/components/FilePickerModal.svelte';
	import ErrorModal from '$lib/components/ErrorModal.svelte';

	let isLoading = $state(true);
	let showFilePicker = $state(false);
	let errorMessage = $state<string | null>(null);
	let currentFile = $state<string | null>(null);
	let pageCount = $state<number | null>(null);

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
		}
	});
</script>

<main>
	{#if isLoading}
		<div class="container">
			<h1>Moddey</h1>
			<p class="status">Loading PDF...</p>
		</div>
	{:else if currentFile}
		<div class="container">
			<h1>Moddey</h1>
			<p class="tagline">The Agile Manx PDF Engine</p>
			<div class="file-info">
				<p class="filename">{currentFile}</p>
				{#if pageCount}
					<p class="pages">{pageCount} pages</p>
				{/if}
			</div>
			<p class="status">PDF loaded successfully! Viewer coming soon...</p>
		</div>
	{:else}
		<div class="container">
			<h1>Moddey</h1>
			<p class="status">No file loaded</p>
		</div>
	{/if}
</main>

{#if showFilePicker}
	<FilePickerModal
		onFileSelected={handleFileSelection}
		onClose={() => {
			showFilePicker = false;
			if (!currentFile) {
				// If no file is loaded and user cancels, close the app
				window.close();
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

  .tagline {
    font-size: 1.25rem;
    margin: 0 0 2rem 0;
    color: #666;
    font-style: italic;
  }

  @media (prefers-color-scheme: dark) {
    .tagline {
      color: #999;
    }
  }

  .status {
    font-size: 0.9rem;
    color: #999;
  }

  @media (prefers-color-scheme: dark) {
    .status {
      color: #666;
    }
  }

  .file-info {
    margin: 2rem 0;
    padding: 1rem;
    background: #f5f5f5;
    border-radius: 8px;
    border-left: 4px solid #007aff;
  }

  @media (prefers-color-scheme: dark) {
    .file-info {
      background: #2a2a2a;
    }
  }

  .filename {
    font-family: 'Courier New', monospace;
    font-size: 0.9rem;
    word-break: break-all;
    margin: 0 0 0.5rem 0;
    color: #333;
  }

  @media (prefers-color-scheme: dark) {
    .filename {
      color: #f0f0f0;
    }
  }

  .pages {
    font-size: 0.85rem;
    color: #666;
    margin: 0;
    font-weight: 600;
  }

  @media (prefers-color-scheme: dark) {
    .pages {
      color: #999;
    }
  }
</style>
