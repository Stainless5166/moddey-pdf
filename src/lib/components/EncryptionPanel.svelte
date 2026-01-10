<script lang="ts">
	import { onMount } from 'svelte';
	import { checkPdfEncryption, encryptPdf, decryptPdf, type EncryptionInfo } from '$lib/tauri-commands';

	let encryptionInfo = $state<EncryptionInfo | null>(null);
	let isLoading = $state(true);
	let error = $state<string | null>(null);
	let successMessage = $state<string | null>(null);
	let isProcessing = $state(false);

	// Encryption form
	let userPassword = $state('');
	let ownerPassword = $state('');
	let outputPath = $state('');

	// Decryption form
	let decryptPassword = $state('');
	let decryptOutputPath = $state('');

	let activeTab = $state<'encrypt' | 'decrypt'>('encrypt');

	async function loadEncryptionInfo() {
		try {
			isLoading = true;
			error = null;
			encryptionInfo = await checkPdfEncryption();
		} catch (e) {
			error = `Failed to check encryption: ${e}`;
			console.error('Encryption check error:', e);
		} finally {
			isLoading = false;
		}
	}

	async function handleEncrypt() {
		if (!userPassword) {
			error = 'Please enter a password';
			return;
		}

		try {
			isProcessing = true;
			error = null;
			successMessage = null;

			const result = await encryptPdf(
				userPassword,
				ownerPassword || undefined,
				outputPath || undefined
			);

			successMessage = `PDF encrypted successfully: ${result}`;
			userPassword = '';
			ownerPassword = '';
			outputPath = '';

			// Reload encryption info
			await loadEncryptionInfo();

			setTimeout(() => {
				successMessage = null;
			}, 5000);
		} catch (e) {
			error = `Failed to encrypt PDF: ${e}`;
			console.error('Encryption error:', e);
		} finally {
			isProcessing = false;
		}
	}

	async function handleDecrypt() {
		if (!decryptPassword) {
			error = 'Please enter a password';
			return;
		}

		try {
			isProcessing = true;
			error = null;
			successMessage = null;

			const result = await decryptPdf(decryptPassword, decryptOutputPath || undefined);

			successMessage = `PDF decrypted successfully: ${result}`;
			decryptPassword = '';
			decryptOutputPath = '';

			// Reload encryption info
			await loadEncryptionInfo();

			setTimeout(() => {
				successMessage = null;
			}, 5000);
		} catch (e) {
			error = `Failed to decrypt PDF: ${e}`;
			console.error('Decryption error:', e);
		} finally {
			isProcessing = false;
		}
	}

	onMount(() => {
		loadEncryptionInfo();
	});
</script>

<div class="encryption-panel">
	<div class="panel-header">
		<h3>PDF Encryption</h3>
	</div>

	{#if isLoading}
		<div class="loading-state">Checking encryption status...</div>
	{:else if error}
		<div class="error-message">{error}</div>
	{:else}
		{#if successMessage}
			<div class="success-message">{successMessage}</div>
		{/if}

		<div class="status-section">
			<div class="status-label">Current Status:</div>
			<div class="status-value" class:encrypted={encryptionInfo?.is_encrypted}>
				{#if encryptionInfo?.is_encrypted}
					&#x1F512; Encrypted
					{#if encryptionInfo.encryption_method}
						<span class="method">({encryptionInfo.encryption_method})</span>
					{/if}
				{:else}
					&#x1F513; Not Encrypted
				{/if}
			</div>
		</div>

		<div class="tabs">
			<button
				class="tab"
				class:active={activeTab === 'encrypt'}
				onclick={() => (activeTab = 'encrypt')}
			>
				Encrypt
			</button>
			<button
				class="tab"
				class:active={activeTab === 'decrypt'}
				onclick={() => (activeTab = 'decrypt')}
				disabled={!encryptionInfo?.is_encrypted}
			>
				Decrypt
			</button>
		</div>

		{#if activeTab === 'encrypt'}
			<div class="tab-content">
				<p class="description">
					Encrypt the PDF with a password. The encrypted PDF will be saved as a new file.
				</p>

				<form onsubmit={(e) => { e.preventDefault(); handleEncrypt(); }}>
					<div class="field">
						<label for="user-password">User Password *</label>
						<input
							type="password"
							id="user-password"
							bind:value={userPassword}
							placeholder="Required to open the PDF"
							disabled={isProcessing}
						/>
					</div>

					<div class="field">
						<label for="owner-password">Owner Password (Optional)</label>
						<input
							type="password"
							id="owner-password"
							bind:value={ownerPassword}
							placeholder="For editing permissions"
							disabled={isProcessing}
						/>
					</div>

					<div class="field">
						<label for="output-path">Output Path (Optional)</label>
						<input
							type="text"
							id="output-path"
							bind:value={outputPath}
							placeholder="Leave empty for auto-generated name"
							disabled={isProcessing}
						/>
					</div>

					<button type="submit" class="action-btn" disabled={isProcessing || !userPassword}>
						{isProcessing ? 'Encrypting...' : 'Encrypt PDF'}
					</button>
				</form>
			</div>
		{:else}
			<div class="tab-content">
				<p class="description">
					Decrypt the encrypted PDF and save as a new unencrypted file.
				</p>

				<form onsubmit={(e) => { e.preventDefault(); handleDecrypt(); }}>
					<div class="field">
						<label for="decrypt-password">Password *</label>
						<input
							type="password"
							id="decrypt-password"
							bind:value={decryptPassword}
							placeholder="Enter PDF password"
							disabled={isProcessing}
						/>
					</div>

					<div class="field">
						<label for="decrypt-output">Output Path (Optional)</label>
						<input
							type="text"
							id="decrypt-output"
							bind:value={decryptOutputPath}
							placeholder="Leave empty for auto-generated name"
							disabled={isProcessing}
						/>
					</div>

					<button type="submit" class="action-btn" disabled={isProcessing || !decryptPassword}>
						{isProcessing ? 'Decrypting...' : 'Decrypt PDF'}
					</button>
				</form>
			</div>
		{/if}
	{/if}
</div>

<style>
	.encryption-panel {
		height: 100%;
		display: flex;
		flex-direction: column;
	}

	.panel-header {
		margin-bottom: 1rem;
	}

	h3 {
		margin: 0;
		font-size: 1.1rem;
		font-weight: 600;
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
		word-break: break-word;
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

	.status-section {
		padding: 1rem;
		background: #f5f5f5;
		border-radius: 6px;
		margin-bottom: 1.5rem;
	}

	@media (prefers-color-scheme: dark) {
		.status-section {
			background: #1a1a1a;
		}
	}

	.status-label {
		font-size: 0.85rem;
		font-weight: 600;
		color: #666;
		margin-bottom: 0.4rem;
	}

	@media (prefers-color-scheme: dark) {
		.status-label {
			color: #aaa;
		}
	}

	.status-value {
		font-size: 1rem;
		font-weight: 600;
		color: #28a745;
	}

	.status-value.encrypted {
		color: #ffc107;
	}

	@media (prefers-color-scheme: dark) {
		.status-value {
			color: #4caf50;
		}

		.status-value.encrypted {
			color: #ff9800;
		}
	}

	.method {
		font-size: 0.85rem;
		font-weight: normal;
		color: #666;
	}

	@media (prefers-color-scheme: dark) {
		.method {
			color: #aaa;
		}
	}

	.tabs {
		display: flex;
		gap: 0.5rem;
		margin-bottom: 1.5rem;
		border-bottom: 2px solid #ddd;
	}

	@media (prefers-color-scheme: dark) {
		.tabs {
			border-bottom-color: #444;
		}
	}

	.tab {
		flex: 1;
		padding: 0.75rem;
		background: none;
		border: none;
		border-bottom: 3px solid transparent;
		font-size: 0.9rem;
		font-weight: 500;
		color: #666;
		cursor: pointer;
		transition: all 0.2s;
		margin-bottom: -2px;
	}

	.tab:hover:not(:disabled) {
		color: #007aff;
	}

	.tab.active {
		color: #007aff;
		border-bottom-color: #007aff;
	}

	.tab:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (prefers-color-scheme: dark) {
		.tab {
			color: #aaa;
		}

		.tab:hover:not(:disabled) {
			color: #0066cc;
		}

		.tab.active {
			color: #0066cc;
			border-bottom-color: #0066cc;
		}
	}

	.tab-content {
		flex: 1;
		overflow-y: auto;
	}

	.description {
		font-size: 0.9rem;
		color: #666;
		margin-bottom: 1.5rem;
		line-height: 1.5;
	}

	@media (prefers-color-scheme: dark) {
		.description {
			color: #aaa;
		}
	}

	form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.field {
		display: flex;
		flex-direction: column;
	}

	label {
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

	input[type='password'],
	input[type='text'] {
		padding: 0.7rem 0.9rem;
		border: 1px solid #ddd;
		border-radius: 4px;
		font-size: 0.9rem;
		background: white;
		color: #333;
	}

	input[type='password']:focus,
	input[type='text']:focus {
		outline: none;
		border-color: #007aff;
	}

	input:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	@media (prefers-color-scheme: dark) {
		input[type='password'],
		input[type='text'] {
			background: #1a1a1a;
			border-color: #444;
			color: #ddd;
		}

		input[type='password']:focus,
		input[type='text']:focus {
			border-color: #0066cc;
		}
	}

	.action-btn {
		padding: 0.9rem;
		background: #007aff;
		color: white;
		border: none;
		border-radius: 4px;
		font-size: 0.95rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s;
		margin-top: 0.5rem;
	}

	.action-btn:hover:not(:disabled) {
		background: #0066cc;
	}

	.action-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (prefers-color-scheme: dark) {
		.action-btn {
			background: #0066cc;
		}

		.action-btn:hover:not(:disabled) {
			background: #0055aa;
		}
	}
</style>
