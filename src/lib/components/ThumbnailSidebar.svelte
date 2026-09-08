<script lang="ts">
	import { onMount } from 'svelte';
	import type { PDFDocumentProxy } from 'pdfjs-dist';

	interface Props {
		pdf: PDFDocumentProxy | null;
		pageCount: number;
		currentPage: number;
		onPageSelect: (page: number) => void;
	}

	let { pdf, pageCount, currentPage, onPageSelect }: Props = $props();

	let thumbnails: { [key: number]: string } = $state({});
	let isGenerating = $state(false);
	let thumbnailContainer: HTMLDivElement;

	async function generateThumbnail(pageNum: number): Promise<string> {
		if (!pdf) return '';

		try {
			const page = await pdf.getPage(pageNum);
			const viewport = page.getViewport({ scale: 0.3 }); // Small scale for thumbnails

			const canvas = document.createElement('canvas');
			const context = canvas.getContext('2d');
			if (!context) return '';

			canvas.height = viewport.height;
			canvas.width = viewport.width;

			await page.render({
				canvasContext: context,
				viewport: viewport,
				canvas: canvas
			}).promise;

			return canvas.toDataURL();
		} catch (e) {
			console.error('Failed to generate thumbnail:', e);
			return '';
		}
	}

	async function generateAllThumbnails() {
		if (!pdf || isGenerating) return;

		isGenerating = true;
		const newThumbnails: { [key: number]: string } = {};

		// Generate thumbnails in batches to avoid blocking
		for (let i = 1; i <= pageCount; i++) {
			const dataUrl = await generateThumbnail(i);
			newThumbnails[i] = dataUrl;

			// Update every 5 thumbnails to show progress
			if (i % 5 === 0) {
				thumbnails = { ...newThumbnails };
			}
		}

		thumbnails = newThumbnails;
		isGenerating = false;
	}

	function scrollToActiveThumbnail() {
		if (!thumbnailContainer) return;

		const activeThumbnail = thumbnailContainer.querySelector('.thumbnail.active');
		if (activeThumbnail) {
			activeThumbnail.scrollIntoView({
				behavior: 'smooth',
				block: 'nearest'
			});
		}
	}

	// Generate thumbnails when PDF is loaded
	$effect(() => {
		if (pdf) {
			generateAllThumbnails();
		}
	});

	// Scroll to active thumbnail when current page changes
	$effect(() => {
		if (currentPage) {
			scrollToActiveThumbnail();
		}
	});
</script>

<div class="thumbnail-sidebar" bind:this={thumbnailContainer}>
	<div class="sidebar-header">
		<h3>Pages</h3>
		{#if isGenerating}
			<span class="generating">Generating...</span>
		{/if}
	</div>

	<div class="thumbnails-container">
		{#each Array.from({ length: pageCount }, (_, i) => i + 1) as pageNum}
			<button
				class="thumbnail"
				class:active={pageNum === currentPage}
				onclick={() => onPageSelect(pageNum)}
				title="Page {pageNum}"
			>
				{#if thumbnails[pageNum]}
					<img src={thumbnails[pageNum]} alt="Page {pageNum}" />
				{:else}
					<div class="thumbnail-placeholder">
						<span>{pageNum}</span>
					</div>
				{/if}
				<div class="thumbnail-label">
					{pageNum}
				</div>
			</button>
		{/each}
	</div>
</div>

<style>
	.thumbnail-sidebar {
		width: 180px;
		background: white;
		border-right: 1px solid #ddd;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		flex-shrink: 0;
	}

	@media (prefers-color-scheme: dark) {
		.thumbnail-sidebar {
			background: #2a2a2a;
			border-right-color: #444;
		}
	}

	.sidebar-header {
		padding: 1rem;
		border-bottom: 1px solid #ddd;
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-shrink: 0;
	}

	@media (prefers-color-scheme: dark) {
		.sidebar-header {
			border-bottom-color: #444;
		}
	}

	.sidebar-header h3 {
		margin: 0;
		font-size: 0.9rem;
		font-weight: 600;
		color: #333;
	}

	@media (prefers-color-scheme: dark) {
		.sidebar-header h3 {
			color: #f0f0f0;
		}
	}

	.generating {
		font-size: 0.75rem;
		color: #999;
		font-style: italic;
	}

	.thumbnails-container {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.thumbnail {
		position: relative;
		background: #f5f5f5;
		border: 2px solid transparent;
		border-radius: 4px;
		padding: 0.5rem;
		cursor: pointer;
		transition: all 0.2s;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
	}

	.thumbnail:hover {
		border-color: #007aff;
		box-shadow: 0 2px 8px rgba(0, 122, 255, 0.2);
	}

	.thumbnail.active {
		border-color: #007aff;
		background: #e3f2fd;
		box-shadow: 0 2px 8px rgba(0, 122, 255, 0.3);
	}

	@media (prefers-color-scheme: dark) {
		.thumbnail {
			background: #1a1a1a;
		}

		.thumbnail:hover {
			border-color: #0066cc;
		}

		.thumbnail.active {
			border-color: #0066cc;
			background: #1a3a5a;
		}
	}

	.thumbnail img {
		width: 100%;
		height: auto;
		display: block;
		border-radius: 2px;
		box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
	}

	.thumbnail-placeholder {
		width: 100%;
		aspect-ratio: 8.5 / 11;
		background: white;
		border: 1px solid #ddd;
		border-radius: 2px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	@media (prefers-color-scheme: dark) {
		.thumbnail-placeholder {
			background: #333;
			border-color: #555;
		}
	}

	.thumbnail-placeholder span {
		font-size: 1.5rem;
		color: #999;
		font-weight: 600;
	}

	.thumbnail-label {
		font-size: 0.75rem;
		color: #666;
		font-weight: 500;
	}

	@media (prefers-color-scheme: dark) {
		.thumbnail-label {
			color: #999;
		}
	}
</style>
