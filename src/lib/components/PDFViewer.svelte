<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { pdfjsLib } from '$lib/pdf-config';
	import type { PDFDocumentProxy, PDFPageProxy } from 'pdfjs-dist';
	import MetadataPanel from './MetadataPanel.svelte';
	import EncryptionPanel from './EncryptionPanel.svelte';
	import ThumbnailSidebar from './ThumbnailSidebar.svelte';

	interface Props {
		pdfBytes: Uint8Array;
		pageCount: number;
		fileName?: string;
		onOpenFile?: () => void;
		onClose?: () => void;
	}

	let { pdfBytes, pageCount, fileName, onOpenFile, onClose }: Props = $props();

	let canvas: HTMLCanvasElement;
	let pdf: PDFDocumentProxy | null = $state(null);
	let currentPage = $state(1);
	let scale = $state(1.5);
	let rotation = $state(0);
	let fitMode = $state<'custom' | 'width' | 'page' | 'auto'>('custom');
	let isLoading = $state(true);
	let error = $state<string | null>(null);
	let isFullscreen = $state(false);
	let showSidebar = $state(false);
	let sidebarTab = $state<'metadata' | 'encrypt'>('metadata');
	let showThumbnails = $state(true);
	let viewMode = $state<'single' | 'infinite'>('infinite');
	let canvasContainer: HTMLDivElement;
	let currentRenderTask: any = null; // Track ongoing render operations
	let pageCanvases: { [key: number]: HTMLCanvasElement } = {}; // For infinite scroll mode

	async function loadPDF() {
		try {
			// Cancel any ongoing render before loading new PDF
			if (currentRenderTask) {
				currentRenderTask.cancel();
				currentRenderTask = null;
			}

			isLoading = true;
			error = null;

			const loadingTask = pdfjsLib.getDocument({ data: pdfBytes });
			pdf = await loadingTask.promise;

			isLoading = false;
			// The $effect will automatically render the page once pdf and canvas are ready
		} catch (e) {
			error = `Failed to load PDF: ${e}`;
			isLoading = false;
			console.error('PDF loading error:', e);
		}
	}

	async function renderPage(pageNum: number) {
		if (!pdf || !canvas) {
			return;
		}

		// Cancel any ongoing render operation
		if (currentRenderTask) {
			currentRenderTask.cancel();
			currentRenderTask = null;
		}

		try {
			const page: PDFPageProxy = await pdf.getPage(pageNum);

			// Calculate scale based on fit mode
			let effectiveScale = scale;
			if (fitMode === 'width' && canvasContainer) {
				const containerWidth = canvasContainer.clientWidth - 64; // padding
				const viewport = page.getViewport({ scale: 1, rotation });
				effectiveScale = containerWidth / viewport.width;
			} else if (fitMode === 'page' && canvasContainer) {
				const containerWidth = canvasContainer.clientWidth - 64;
				const containerHeight = canvasContainer.clientHeight - 64;
				const viewport = page.getViewport({ scale: 1, rotation });
				const widthScale = containerWidth / viewport.width;
				const heightScale = containerHeight / viewport.height;
				effectiveScale = Math.min(widthScale, heightScale);
			} else if (fitMode === 'auto') {
				effectiveScale = 1.0;
			}

			const viewport = page.getViewport({ scale: effectiveScale, rotation });

			const context = canvas.getContext('2d');
			if (!context) {
				throw new Error('Failed to get canvas context');
			}

			canvas.height = viewport.height;
			canvas.width = viewport.width;

			const renderContext = {
				canvasContext: context,
				viewport: viewport,
				canvas: canvas
			};

			// Store the render task so we can cancel it if needed
			currentRenderTask = page.render(renderContext);

			await currentRenderTask.promise;
			currentRenderTask = null;
		} catch (e) {
			// Ignore cancellation errors
			if (e && typeof e === 'object' && 'name' in e && e.name === 'RenderingCancelledException') {
				return;
			}
			error = `Failed to render page: ${e}`;
			console.error('Page rendering error:', e);
		}
	}

	function nextPage() {
		if (currentPage < pageCount) {
			if (viewMode === 'single') {
				currentPage++;
			} else {
				scrollToPage(currentPage + 1);
			}
		}
	}

	function previousPage() {
		if (currentPage > 1) {
			if (viewMode === 'single') {
				currentPage--;
			} else {
				scrollToPage(currentPage - 1);
			}
		}
	}

	function zoomIn() {
		fitMode = 'custom';
		scale = Math.min(scale + 0.25, 5);
	}

	function zoomOut() {
		fitMode = 'custom';
		scale = Math.max(scale - 0.25, 0.25);
	}

	function resetZoom() {
		fitMode = 'custom';
		scale = 1.5;
	}

	function rotateClockwise() {
		rotation = (rotation + 90) % 360;
	}

	function rotateCounterClockwise() {
		rotation = (rotation - 90 + 360) % 360;
	}

	function setFitMode(mode: 'width' | 'page' | 'auto') {
		fitMode = mode;
	}

	function toggleFullscreen() {
		if (!document.fullscreenElement) {
			document.documentElement.requestFullscreen();
			isFullscreen = true;
		} else {
			document.exitFullscreen();
			isFullscreen = false;
		}
	}

	function printPDF() {
		window.print();
	}

	function toggleSidebar(tab?: 'metadata' | 'encrypt') {
		if (tab) {
			if (showSidebar && sidebarTab === tab) {
				showSidebar = false;
			} else {
				sidebarTab = tab;
				showSidebar = true;
			}
		} else {
			showSidebar = !showSidebar;
		}
	}

	function goToPage(page: number) {
		if (page >= 1 && page <= pageCount) {
			if (viewMode === 'single') {
				currentPage = page;
			} else {
				scrollToPage(page);
			}
		}
	}

	async function renderPageInfinite(pageNum: number, canvas: HTMLCanvasElement) {
		if (!pdf) return;

		try {
			const page: PDFPageProxy = await pdf.getPage(pageNum);

			// Calculate scale based on fit mode
			let effectiveScale = scale;
			if (fitMode === 'width' && canvasContainer) {
				const containerWidth = canvasContainer.clientWidth - 64;
				const viewport = page.getViewport({ scale: 1, rotation });
				effectiveScale = containerWidth / viewport.width;
			} else if (fitMode === 'auto') {
				effectiveScale = 1.0;
			}

			const viewport = page.getViewport({ scale: effectiveScale, rotation });

			const context = canvas.getContext('2d');
			if (!context) return;

			canvas.height = viewport.height;
			canvas.width = viewport.width;

			await page.render({
				canvasContext: context,
				viewport: viewport,
				canvas: canvas
			}).promise;
		} catch (e) {
			console.error(`Failed to render page ${pageNum}:`, e);
		}
	}

	async function renderAllPagesInfinite() {
		if (!pdf || viewMode !== 'infinite') return;

		for (let i = 1; i <= pageCount; i++) {
			const canvas = pageCanvases[i];
			if (canvas) {
				await renderPageInfinite(i, canvas);
			}
		}
	}

	function handleScroll(e: Event) {
		if (viewMode !== 'infinite' || !canvasContainer) return;

		const container = e.target as HTMLDivElement;
		const scrollTop = container.scrollTop;
		const containerHeight = container.clientHeight;

		// Find which page is most visible
		let maxVisibleArea = 0;
		let mostVisiblePage = currentPage;

		for (let i = 1; i <= pageCount; i++) {
			const pageElement = container.querySelector(`[data-page="${i}"]`) as HTMLElement;
			if (!pageElement) continue;

			const rect = pageElement.getBoundingClientRect();
			const containerRect = container.getBoundingClientRect();

			const visibleTop = Math.max(rect.top, containerRect.top);
			const visibleBottom = Math.min(rect.bottom, containerRect.bottom);
			const visibleArea = Math.max(0, visibleBottom - visibleTop);

			if (visibleArea > maxVisibleArea) {
				maxVisibleArea = visibleArea;
				mostVisiblePage = i;
			}
		}

		if (mostVisiblePage !== currentPage) {
			currentPage = mostVisiblePage;
		}
	}

	function scrollToPage(pageNum: number) {
		if (viewMode !== 'infinite' || !canvasContainer) return;

		const pageElement = canvasContainer.querySelector(`[data-page="${pageNum}"]`) as HTMLElement;
		if (pageElement) {
			pageElement.scrollIntoView({ behavior: 'smooth', block: 'start' });
		}
	}

	// Effect to render page when PDF, canvas are ready, or when view settings change
	$effect(() => {
		// Include dependencies: currentPage, scale, rotation, fitMode, viewMode
		const deps = { currentPage, scale, rotation, fitMode, viewMode };

		if (pdf && !isLoading) {
			if (viewMode === 'single' && canvas) {
				renderPage(currentPage);
			} else if (viewMode === 'infinite') {
				renderAllPagesInfinite();
			}
		}
	});

	function handleKeydown(e: KeyboardEvent) {
		// Ctrl/Cmd + O: Open file
		if ((e.ctrlKey || e.metaKey) && e.key === 'o' && onOpenFile) {
			e.preventDefault();
			onOpenFile();
		}
		// Ctrl/Cmd + W: Close
		if ((e.ctrlKey || e.metaKey) && e.key === 'w' && onClose) {
			e.preventDefault();
			onClose();
		}
	}

	onMount(() => {
		loadPDF();

		// Listen for fullscreen changes
		document.addEventListener('fullscreenchange', () => {
			isFullscreen = !!document.fullscreenElement;
		});

		// Listen for keyboard shortcuts
		window.addEventListener('keydown', handleKeydown);

		return () => {
			window.removeEventListener('keydown', handleKeydown);
		};
	});

	onDestroy(() => {
		// Cancel any ongoing render operation when component unmounts
		if (currentRenderTask) {
			currentRenderTask.cancel();
			currentRenderTask = null;
		}
	});
</script>

<div class="pdf-viewer">
	{#if isLoading}
		<div class="loading">Loading PDF...</div>
	{:else if error}
		<div class="error">{error}</div>
	{:else}
		<div class="toolbar">
			<div class="toolbar-section file-section">
				{#if fileName}
					<span class="file-name" title={fileName}>{fileName}</span>
				{/if}
				{#if onOpenFile}
					<button onclick={onOpenFile} title="Open File (Ctrl+O)" class="icon-btn">
						&#x1F4C1;
					</button>
				{/if}
			</div>

			<div class="toolbar-divider"></div>

			<div class="toolbar-section">
				<button onclick={previousPage} disabled={currentPage <= 1} title="Previous Page">
					&#x25C0;
				</button>
				<input
					type="number"
					value={currentPage}
					min="1"
					max={pageCount}
					onchange={(e) => goToPage(parseInt(e.currentTarget.value))}
					class="page-input"
				/>
				<span class="page-info">/ {pageCount}</span>
				<button onclick={nextPage} disabled={currentPage >= pageCount} title="Next Page">
					&#x25B6;
				</button>
			</div>

			<div class="toolbar-section">
				<button onclick={zoomOut} title="Zoom Out">&#x2212;</button>
				<button onclick={resetZoom} title="Reset Zoom">100%</button>
				<button onclick={zoomIn} title="Zoom In">&#x2b;</button>
				<span class="zoom-level">{Math.round(scale * 100)}%</span>
			</div>

			<div class="toolbar-section">
				<button
					onclick={() => setFitMode('width')}
					class:active={fitMode === 'width'}
					title="Fit to Width"
				>
					&#x2194;
				</button>
				<button
					onclick={() => setFitMode('page')}
					class:active={fitMode === 'page'}
					title="Fit to Page"
				>
					&#x25A2;
				</button>
				<button
					onclick={() => setFitMode('auto')}
					class:active={fitMode === 'auto'}
					title="Actual Size"
				>
					1:1
				</button>
			</div>

			<div class="toolbar-section">
				<button onclick={rotateCounterClockwise} title="Rotate Counterclockwise">
					&#x21BA;
				</button>
				<button onclick={rotateClockwise} title="Rotate Clockwise">&#x21BB;</button>
			</div>

			<div class="toolbar-section">
				<button
					onclick={() => toggleSidebar('metadata')}
					class:active={showSidebar && sidebarTab === 'metadata'}
					title="Metadata"
				>
					&#x2139;
				</button>
				<button
					onclick={() => toggleSidebar('encrypt')}
					class:active={showSidebar && sidebarTab === 'encrypt'}
					title="Encrypt/Decrypt"
				>
					&#x1F512;
				</button>
			</div>

			<div class="toolbar-section">
				<button
					onclick={() => (showThumbnails = !showThumbnails)}
					class:active={showThumbnails}
					title="Toggle Thumbnails"
				>
					&#x1F5BC;
				</button>
				<button
					onclick={() => (viewMode = viewMode === 'single' ? 'infinite' : 'single')}
					class:active={viewMode === 'infinite'}
					title={viewMode === 'single' ? 'Infinite Scroll' : 'Single Page'}
				>
					{#if viewMode === 'single'}&#x2630;{:else}&#x1F4C4;{/if}
				</button>
			</div>

			<div class="toolbar-section">
				<button onclick={printPDF} title="Print">&#x1F5B6;</button>
				<button onclick={toggleFullscreen} title="Fullscreen">
					{#if isFullscreen}&#x26CB;{:else}&#x26F6;{/if}
				</button>
			</div>

			{#if onClose}
				<div class="toolbar-section close-section">
					<button onclick={onClose} title="Close (Ctrl+W)" class="close-btn">
						&#x2715;
					</button>
				</div>
			{/if}
		</div>

		<div class="content-wrapper">
			{#if showThumbnails}
				<ThumbnailSidebar
					{pdf}
					{pageCount}
					{currentPage}
					onPageSelect={(page) => {
						if (viewMode === 'single') {
							currentPage = page;
						} else {
							scrollToPage(page);
						}
					}}
				/>
			{/if}

			{#if showSidebar}
				<div class="sidebar">
					<div class="sidebar-content">
						{#if sidebarTab === 'metadata'}
							<MetadataPanel />
						{:else if sidebarTab === 'encrypt'}
							<EncryptionPanel />
						{/if}
					</div>
				</div>
			{/if}

			<div class="canvas-container" bind:this={canvasContainer} onscroll={handleScroll}>
				{#if viewMode === 'single'}
					<canvas bind:this={canvas}></canvas>
				{:else}
					<!-- Infinite scroll view -->
					<div class="pages-container">
						{#each Array.from({ length: pageCount }, (_, i) => i + 1) as pageNum}
							<div class="page-wrapper" data-page={pageNum}>
								<canvas
									bind:this={pageCanvases[pageNum]}
									class="page-canvas"
								></canvas>
								<div class="page-number">Page {pageNum}</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	.pdf-viewer {
		display: flex;
		flex-direction: column;
		height: 100vh;
		width: 100%;
		overflow: hidden;
	}

	.loading,
	.error {
		display: flex;
		justify-content: center;
		align-items: center;
		height: 100%;
		font-size: 1.25rem;
	}

	.error {
		color: #d32f2f;
	}

	.toolbar {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.5rem 1rem;
		border-bottom: 1px solid #ddd;
		background: white;
		flex-shrink: 0;
		gap: 1rem;
		flex-wrap: wrap;
	}

	@media (prefers-color-scheme: dark) {
		.toolbar {
			background: #2a2a2a;
			border-bottom-color: #444;
		}
	}

	.toolbar-section {
		display: flex;
		gap: 0.5rem;
		align-items: center;
	}

	.toolbar-divider {
		width: 1px;
		height: 24px;
		background: #ddd;
		margin: 0 0.25rem;
	}

	@media (prefers-color-scheme: dark) {
		.toolbar-divider {
			background: #555;
		}
	}

	.file-section {
		flex: 1;
		min-width: 200px;
		overflow: hidden;
	}

	.file-name {
		font-size: 0.9rem;
		font-weight: 500;
		color: #333;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		max-width: 300px;
		display: inline-block;
		vertical-align: middle;
	}

	@media (prefers-color-scheme: dark) {
		.file-name {
			color: #f0f0f0;
		}
	}

	.close-section {
		margin-left: auto;
	}

	.close-btn {
		background: transparent;
		color: #666;
		border: none;
		font-size: 1.2rem;
		padding: 0.4rem 0.6rem;
	}

	.close-btn:hover:not(:disabled) {
		background: #fee;
		color: #d32f2f;
		border-color: transparent;
	}

	@media (prefers-color-scheme: dark) {
		.close-btn {
			color: #999;
		}

		.close-btn:hover:not(:disabled) {
			background: #400;
			color: #f88;
		}
	}

	.icon-btn {
		font-size: 1.1rem;
	}

	button {
		padding: 0.5rem 0.75rem;
		border: 1px solid #ddd;
		border-radius: 4px;
		background: white;
		cursor: pointer;
		font-size: 1rem;
		transition: all 0.2s;
		min-width: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	button:hover:not(:disabled) {
		background: #f5f5f5;
		border-color: #007aff;
	}

	button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	button.active {
		background: #007aff;
		color: white;
		border-color: #007aff;
	}

	@media (prefers-color-scheme: dark) {
		button {
			background: #333;
			border-color: #555;
			color: #f0f0f0;
		}

		button:hover:not(:disabled) {
			background: #444;
		}

		button.active {
			background: #0066cc;
			border-color: #0066cc;
		}
	}

	.page-input {
		width: 60px;
		padding: 0.4rem;
		border: 1px solid #ddd;
		border-radius: 4px;
		text-align: center;
		font-size: 0.9rem;
		background: white;
	}

	@media (prefers-color-scheme: dark) {
		.page-input {
			background: #333;
			border-color: #555;
			color: #f0f0f0;
		}
	}

	.page-info,
	.zoom-level {
		font-size: 0.9rem;
		color: #666;
		font-weight: 500;
		user-select: none;
	}

	@media (prefers-color-scheme: dark) {
		.page-info,
		.zoom-level {
			color: #999;
		}
	}

	.content-wrapper {
		display: flex;
		flex: 1;
		overflow: hidden;
	}

	.sidebar {
		width: 360px;
		border-right: 1px solid #ddd;
		background: white;
		overflow: hidden;
		flex-shrink: 0;
		display: flex;
		flex-direction: column;
	}

	@media (prefers-color-scheme: dark) {
		.sidebar {
			background: #2a2a2a;
			border-right-color: #444;
		}
	}

	.sidebar-content {
		padding: 1.5rem;
		flex: 1;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.canvas-container {
		flex: 1;
		overflow: auto;
		display: flex;
		justify-content: center;
		align-items: flex-start;
		padding: 2rem;
		background: #f5f5f5;
	}

	@media (prefers-color-scheme: dark) {
		.canvas-container {
			background: #1a1a1a;
		}
	}

	canvas {
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
		display: block;
	}

	@media (prefers-color-scheme: dark) {
		canvas {
			box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
		}
	}

	.pages-container {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2rem;
		padding: 2rem;
	}

	.page-wrapper {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
	}

	.page-canvas {
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
		display: block;
	}

	@media (prefers-color-scheme: dark) {
		.page-canvas {
			box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
		}
	}

	.page-number {
		font-size: 0.85rem;
		color: #666;
		font-weight: 500;
		user-select: none;
	}

	@media (prefers-color-scheme: dark) {
		.page-number {
			color: #999;
		}
	}
</style>
