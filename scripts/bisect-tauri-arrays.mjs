// Bisecta los ELEMENTOS de arrays dentro del tauri.conf.json.
//
// Uso: node scripts/bisect-tauri-arrays.mjs

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const CONFIG = path.join(ROOT, 'src-tauri', 'tauri.conf.json');

const original = fs.readFileSync(CONFIG, 'utf8');
const ORIGINAL = JSON.parse(original);

function buildFails() {
  try {
    execFileSync(
      'cargo',
      [
        '+stable-x86_64-pc-windows-gnu',
        'check',
        '--manifest-path',
        path.join(ROOT, 'src-tauri', 'Cargo.toml'),
      ],
      { cwd: ROOT, stdio: 'pipe', env: process.env },
    );
    return false;
  } catch {
    return true;
  }
}

/** Elimina el elemento `idx` del array en la ruta `dotted`. */
function withoutArrayItem(obj, dotted, idx) {
  const clone = JSON.parse(JSON.stringify(obj));
  const parts = dotted.split('.');
  let cur = clone;
  for (let i = 0; i < parts.length - 1; i++) {
    if (!cur || typeof cur !== 'object') return null;
    cur = cur[parts[i]];
  }
  if (!cur || !Array.isArray(cur)) return null;
  if (idx >= cur.length) return null;
  cur.splice(idx, 1);
  return clone;
}

/** Lista rutas de arrays. */
function listArrayPaths(obj, prefix = '', depth = 0, out = []) {
  if (depth > 4 || !obj || typeof obj !== 'object') return out;
  for (const [key, value] of Object.entries(obj)) {
    const p = prefix ? `${prefix}.${key}` : key;
    if (Array.isArray(value)) {
      out.push(p);
    } else if (value && typeof value === 'object') {
      listArrayPaths(value, p, depth + 1, out);
    }
  }
  return out;
}

try {
  console.log('▸ Confirmando el error...');
  if (!buildFails()) {
    console.log('  El build pasa.');
    process.exit(0);
  }

  const arrayPaths = listArrayPaths(ORIGINAL);
  for (const ap of arrayPaths) {
    const len = ORIGINAL;
    let count = 0;
    let cur = len;
    const parts = ap.split('.');
    for (const part of parts) cur = cur[part];
    count = cur.length;

    for (let i = 0; i < count; i++) {
      const modified = withoutArrayItem(ORIGINAL, ap, i);
      if (!modified) continue;
      fs.writeFileSync(CONFIG, JSON.stringify(modified, null, 2));
      if (!buildFails()) {
        console.log(`  ✔ QUITANDO ${ap}[${i}] el error desaparece  ← CULPABLE`);
        console.log(`     valor: ${JSON.stringify(cur[i]).slice(0, 200)}`);
      }
    }
  }
} finally {
  fs.writeFileSync(CONFIG, original);
  console.log('▸ Config restaurado.');
}
