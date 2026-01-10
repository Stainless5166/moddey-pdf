// Moddey - Tauri Command Invocations
// Type-safe wrappers for Rust backend commands

import { invoke } from '@tauri-apps/api/core';

export interface ValidationResult {
	valid: boolean;
	error: string | null;
	page_count: number | null;
}

/**
 * Validates if a file path points to a valid, readable PDF
 */
export async function validatePdfFile(filePath: string): Promise<ValidationResult> {
	return await invoke<ValidationResult>('validate_pdf_file', { filePath });
}

/**
 * Opens a native file picker dialog for selecting a PDF file
 */
export async function openFilePicker(): Promise<string | null> {
	return await invoke<string | null>('open_file_picker');
}

/**
 * Gets the file path that was provided via command-line arguments at startup
 */
export async function getStartupFile(): Promise<string | null> {
	return await invoke<string | null>('get_startup_file');
}

/**
 * Sets the current file being viewed in the application state
 */
export async function setCurrentFile(filePath: string): Promise<void> {
	return await invoke('set_current_file', { filePath });
}

/**
 * Gets the current file being viewed from the application state
 */
export async function getCurrentFile(): Promise<string | null> {
	return await invoke<string | null>('get_current_file');
}
