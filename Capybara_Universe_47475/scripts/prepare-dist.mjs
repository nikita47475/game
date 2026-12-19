import { mkdir, copyFile } from 'node:fs/promises';
await mkdir('dist', { recursive: true });
await copyFile('src/index.html', 'dist/index.html');
console.log('Prepared Tauri bootstrap page.');
