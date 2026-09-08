// PDF.js configuration and worker setup
import * as pdfjsLib from 'pdfjs-dist';

// Configure the worker source
// In development, Vite will handle this automatically
// In production, the worker will be bundled
pdfjsLib.GlobalWorkerOptions.workerSrc = new URL(
	'pdfjs-dist/build/pdf.worker.min.mjs',
	import.meta.url
).toString();

export { pdfjsLib };
