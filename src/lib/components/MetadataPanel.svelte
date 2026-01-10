<script lang="ts">
	import { onMount } from 'svelte';
	import { getPdfMetadata, updatePdfMetadata, type PdfMetadata } from '$lib/tauri-commands';

	let metadata = $state<PdfMetadata>({
		title: null,
		author: null,
		subject: null,
		keywords: null,
		creator: null,
		producer: null,
		creation_date: null,
		modification_date: null
	});

	let isEditing = $state(false);
	let isLoading = $state(true);
	let error = $state<string | null>(null);
	let successMessage = $state<string | null>(null);
	let isSaving = $state(false);

	async function loadMetadata() {
		try {
			isLoading = true;
			error = null;
			metadata = await getPdfMetadata();
		} catch (e) {
			error = `Failed to load metadata: ${e}`;
			console.error('Metadata loading error:', e);
		} finally {
			isLoading = false;
		}
	}

	async function saveMetadata() {
		try {
			isSaving = true;
			error = null;
			successMessage = null;

			await updatePdfMetadata(metadata);
			successMessage = 'Metadata updated successfully';
			isEditing = false;

			// Reload to get updated data
			await loadMetadata();

			// Clear success message after 3 seconds
			setTimeout(() => {
				successMessage = null;
			}, 3000);
		} catch (e) {
			error = `Failed to save metadata: ${e}`;
			console.error('Metadata save error:', e);
		} finally {
			isSaving = false;
		}
	}

	function cancelEdit() {
		isEditing = false;
		loadMetadata();
	}

	onMount(() => {
		loadMetadata();
	});
</script>

<div class="metadata-panel">
	<div class="panel-header">
		<h3>Document Metadata</h3>
		{#if !isEditing}
			<button class="edit-btn" onclick={() => (isEditing = true)}>Edit</button>
		{/if}
	</div>

	{#if isLoading}
		<div class="loading-state">Loading metadata...</div>
	{:else if error}
		<div class="error-message">{error}</div>
	{:else}
		{#if successMessage}
			<div class="success-message">{successMessage}</div>
		{/if}

		<div class="metadata-fields">
			<div class="field">
				<label for="title">Title</label>
				{#if isEditing}
					<input type="text" id="title" bind:value={metadata.title} />
				{:else}
					<div class="field-value">{metadata.title || '(not set)'}</div>
				{/if}
			</div>

			<div class="field">
				<label for="author">Author</label>
				{#if isEditing}
					<input type="text" id="author" bind:value={metadata.author} />
				{:else}
					<div class="field-value">{metadata.author || '(not set)'}</div>
				{/if}
			</div>

			<div class="field">
				<label for="subject">Subject</label>
				{#if isEditing}
					<input type="text" id="subject" bind:value={metadata.subject} />
				{:else}
					<div class="field-value">{metadata.subject || '(not set)'}</div>
				{/if}
			</div>

			<div class="field">
				<label for="keywords">Keywords</label>
				{#if isEditing}
					<input type="text" id="keywords" bind:value={metadata.keywords} />
				{:else}
					<div class="field-value">{metadata.keywords || '(not set)'}</div>
				{/if}
			</div>

			<div class="field">
				<label for="creator">Creator</label>
				<div class="field-value">{metadata.creator || '(not set)'}</div>
			</div>

			<div class="field">
				<label for="producer">Producer</label>
				<div class="field-value">{metadata.producer || '(not set)'}</div>
			</div>

			<div class="field">
				<label for="creation-date">Creation Date</label>
				<div class="field-value">{metadata.creation_date || '(not set)'}</div>
			</div>

			<div class="field">
				<label for="mod-date">Modification Date</label>
				<div class="field-value">{metadata.modification_date || '(not set)'}</div>
			</div>
		</div>

		{#if isEditing}
			<div class="action-buttons">
				<button class="cancel-btn" onclick={cancelEdit} disabled={isSaving}>Cancel</button>
				<button class="save-btn" onclick={saveMetadata} disabled={isSaving}>
					{isSaving ? 'Saving...' : 'Save'}
				</button>
			</div>
		{/if}
	{/if}
</div>

<style>
	.metadata-panel {
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	.panel-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1rem;
	}

	h3 {
		margin: 0;
		font-size: 1.1rem;
		font-weight: 600;
	}

	.edit-btn {
		padding: 0.4rem 0.8rem;
		font-size: 0.85rem;
		background: #007aff;
		color: white;
		border: none;
		border-radius: 4px;
		cursor: pointer;
	}

	.edit-btn:hover {
		background: #0066cc;
	}

	@media (prefers-color-scheme: dark) {
		.edit-btn {
			background: #0066cc;
		}

		.edit-btn:hover {
			background: #0055aa;
		}
	}

	.loading-state {
		padding: 2rem;
		text-align: center;
		color: #999;
	}

	.error-message {
		padding: 0.75rem;
		background: #fee;
		color: #c00;
		border-radius: 4px;
		margin-bottom: 1rem;
		font-size: 0.9rem;
	}

	.success-message {
		padding: 0.75rem;
		background: #efe;
		color: #060;
		border-radius: 4px;
		margin-bottom: 1rem;
		font-size: 0.9rem;
	}

	@media (prefers-color-scheme: dark) {
		.error-message {
			background: #400;
			color: #faa;
		}

		.success-message {
			background: #040;
			color: #afa;
		}
	}

	.metadata-fields {
		flex: 1;
		overflow-y: auto;
	}

	.field {
		margin-bottom: 1.25rem;
	}

	label {
		display: block;
		font-size: 0.85rem;
		font-weight: 600;
		color: #666;
		margin-bottom: 0.4rem;
	}

	@media (prefers-color-scheme: dark) {
		label {
			color: #aaa;
		}
	}

	.field-value {
		padding: 0.6rem 0.8rem;
		background: #f5f5f5;
		border-radius: 4px;
		font-size: 0.9rem;
		color: #333;
		word-break: break-word;
	}

	@media (prefers-color-scheme: dark) {
		.field-value {
			background: #1a1a1a;
			color: #ddd;
		}
	}

	input[type='text'] {
		width: 100%;
		padding: 0.6rem 0.8rem;
		border: 1px solid #ddd;
		border-radius: 4px;
		font-size: 0.9rem;
		background: white;
		color: #333;
	}

	input[type='text']:focus {
		outline: none;
		border-color: #007aff;
	}

	@media (prefers-color-scheme: dark) {
		input[type='text'] {
			background: #1a1a1a;
			border-color: #444;
			color: #ddd;
		}

		input[type='text']:focus {
			border-color: #0066cc;
		}
	}

	.action-buttons {
		display: flex;
		gap: 0.75rem;
		margin-top: 1.5rem;
		padding-top: 1rem;
		border-top: 1px solid #ddd;
	}

	@media (prefers-color-scheme: dark) {
		.action-buttons {
			border-top-color: #444;
		}
	}

	.cancel-btn,
	.save-btn {
		flex: 1;
		padding: 0.7rem;
		border: none;
		border-radius: 4px;
		font-size: 0.9rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s;
	}

	.cancel-btn {
		background: #f5f5f5;
		color: #666;
	}

	.cancel-btn:hover:not(:disabled) {
		background: #e5e5e5;
	}

	.save-btn {
		background: #007aff;
		color: white;
	}

	.save-btn:hover:not(:disabled) {
		background: #0066cc;
	}

	.cancel-btn:disabled,
	.save-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (prefers-color-scheme: dark) {
		.cancel-btn {
			background: #333;
			color: #aaa;
		}

		.cancel-btn:hover:not(:disabled) {
			background: #444;
		}

		.save-btn {
			background: #0066cc;
		}

		.save-btn:hover:not(:disabled) {
			background: #0055aa;
		}
	}
</style>
