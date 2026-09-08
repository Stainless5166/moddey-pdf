<script lang="ts">
	import { openFilePicker, exitApp } from '$lib/tauri-commands';

	interface Props {
		onFileSelected: (filePath: string) => void;
		onClose?: () => void;
	}

	let { onFileSelected, onClose }: Props = $props();

	let isSelecting = $state(false);

	async function handleSelectFile() {
		isSelecting = true;
		try {
			const filePath = await openFilePicker();
			if (filePath) {
				onFileSelected(filePath);
			}
		} catch (error) {
			console.error('Failed to open file picker:', error);
			alert(`Failed to open file picker: ${error}`);
		} finally {
			isSelecting = false;
		}
	}

	async function handleQuit() {
		if (onClose) {
			onClose();
		} else {
			// Exit the application if no close handler provided
			try {
				await exitApp();
			} catch (error) {
				console.error('Failed to exit app:', error);
				window.close();
			}
		}
	}
</script>

<div class="modal-backdrop" role="dialog" aria-modal="true">
	<div class="modal">
		<h2>Welcome to Moddey</h2>
		<p>Please select a PDF file to open</p>

		<div class="actions">
			<button onclick={handleSelectFile} disabled={isSelecting} class="primary">
				{isSelecting ? 'Opening...' : 'Select PDF File'}
			</button>
			<button onclick={handleQuit} disabled={isSelecting} class="secondary">
				{onClose ? 'Cancel' : 'Quit'}
			</button>
		</div>
	</div>
</div>

<style>
	.modal-backdrop {
		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;
		background-color: rgba(0, 0, 0, 0.5);
		display: flex;
		justify-content: center;
		align-items: center;
		z-index: 1000;
		backdrop-filter: blur(4px);
	}

	.modal {
		background: white;
		padding: 2rem;
		border-radius: 8px;
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.15);
		max-width: 400px;
		width: 90%;
	}

	@media (prefers-color-scheme: dark) {
		.modal {
			background: #2a2a2a;
			box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
		}
	}

	h2 {
		margin: 0 0 0.5rem 0;
		font-size: 1.5rem;
		color: #333;
	}

	@media (prefers-color-scheme: dark) {
		h2 {
			color: #f0f0f0;
		}
	}

	p {
		margin: 0 0 1.5rem 0;
		color: #666;
	}

	@media (prefers-color-scheme: dark) {
		p {
			color: #999;
		}
	}

	.actions {
		display: flex;
		gap: 0.75rem;
		flex-direction: column;
	}

	button {
		padding: 0.75rem 1.5rem;
		border: none;
		border-radius: 6px;
		font-size: 1rem;
		cursor: pointer;
		transition: all 0.2s;
		font-weight: 500;
	}

	button:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.primary {
		background: #007aff;
		color: white;
	}

	.primary:hover:not(:disabled) {
		background: #0056b3;
	}

	.secondary {
		background: transparent;
		color: #666;
		border: 1px solid #ddd;
	}

	.secondary:hover:not(:disabled) {
		background: #f5f5f5;
	}

	@media (prefers-color-scheme: dark) {
		.secondary {
			color: #999;
			border-color: #444;
		}

		.secondary:hover:not(:disabled) {
			background: #333;
		}
	}
</style>
