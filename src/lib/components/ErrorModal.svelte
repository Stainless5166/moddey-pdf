<script lang="ts">
	interface Props {
		title: string;
		message: string;
		onClose: () => void;
		onRetry?: () => void;
	}

	let { title, message, onClose, onRetry }: Props = $props();
</script>

<div class="modal-backdrop" role="dialog" aria-modal="true">
	<div class="modal">
		<div class="error-icon">⚠</div>
		<h2>{title}</h2>
		<p>{message}</p>

		<div class="actions">
			{#if onRetry}
				<button onclick={onRetry} class="primary">Try Again</button>
			{/if}
			<button onclick={onClose} class="secondary">
				{onRetry ? 'Cancel' : 'Close'}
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
		max-width: 500px;
		width: 90%;
	}

	@media (prefers-color-scheme: dark) {
		.modal {
			background: #2a2a2a;
			box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
		}
	}

	.error-icon {
		font-size: 3rem;
		text-align: center;
		margin-bottom: 1rem;
	}

	h2 {
		margin: 0 0 0.5rem 0;
		font-size: 1.5rem;
		color: #d32f2f;
		text-align: center;
	}

	@media (prefers-color-scheme: dark) {
		h2 {
			color: #f44336;
		}
	}

	p {
		margin: 0 0 1.5rem 0;
		color: #666;
		line-height: 1.5;
		text-align: center;
	}

	@media (prefers-color-scheme: dark) {
		p {
			color: #999;
		}
	}

	.actions {
		display: flex;
		gap: 0.75rem;
		justify-content: center;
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

	.primary {
		background: #007aff;
		color: white;
	}

	.primary:hover {
		background: #0056b3;
	}

	.secondary {
		background: transparent;
		color: #666;
		border: 1px solid #ddd;
	}

	.secondary:hover {
		background: #f5f5f5;
	}

	@media (prefers-color-scheme: dark) {
		.secondary {
			color: #999;
			border-color: #444;
		}

		.secondary:hover {
			background: #333;
		}
	}
</style>
