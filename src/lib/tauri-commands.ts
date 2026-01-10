// Moddey - Tauri Command Invocations
// Type-safe wrappers for Rust backend commands

import { invoke } from '@tauri-apps/api/core';

export interface ValidationResult {
	valid: boolean;
	error: string | null;
	page_count: number | null;
}

export interface PdfMetadata {
	title: string | null;
	author: string | null;
	subject: string | null;
	keywords: string | null;
	creator: string | null;
	producer: string | null;
	creation_date: string | null;
	modification_date: string | null;
}

export interface EncryptionInfo {
	is_encrypted: boolean;
	encryption_method: string | null;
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

/**
 * Gets the PDF bytes for the currently loaded file
 */
export async function getPdfBytes(): Promise<Uint8Array> {
	return await invoke<number[]>('get_pdf_bytes').then((bytes) => new Uint8Array(bytes));
}

/**
 * Gets the PDF metadata from the currently loaded file
 */
export async function getPdfMetadata(): Promise<PdfMetadata> {
	return await invoke<PdfMetadata>('get_pdf_metadata');
}

/**
 * Updates PDF metadata and optionally saves to a new file
 */
export async function updatePdfMetadata(
	metadata: PdfMetadata,
	outputPath?: string
): Promise<string> {
	return await invoke<string>('update_pdf_metadata', { metadata, outputPath });
}

/**
 * Checks if the current PDF is encrypted
 */
export async function checkPdfEncryption(): Promise<EncryptionInfo> {
	return await invoke<EncryptionInfo>('check_pdf_encryption');
}

/**
 * Decrypts a PDF with the given password
 */
export async function decryptPdf(password: string, outputPath?: string): Promise<string> {
	return await invoke<string>('decrypt_pdf', { password, outputPath });
}

/**
 * Encrypts a PDF with the given password(s)
 */
export async function encryptPdf(
	userPassword: string,
	ownerPassword?: string,
	outputPath?: string
): Promise<string> {
	return await invoke<string>('encrypt_pdf', { userPassword, ownerPassword, outputPath });
}

/**
 * Exits the application
 */
export async function exitApp(): Promise<void> {
	return await invoke('exit_app');
}
