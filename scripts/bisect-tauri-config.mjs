// Bisecta el tauri.conf.json localizando el campo que provoca un error
// concreto del build script de Tauri.
//
// Uso: node scripts/bisect-tauri-config.mjs [patrón-de-error]
//
// A diferencia de un simple "el build falla", este script busca el mensaje de
// error concreto en la salida, de modo que funciona aunque el crate tenga
// otros errores de compilación pendientes.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const CONFIG = path.join(ROOT, 'src-tauri', 'tauri.conf.json');

const PATTERN = process.argv[2] ?? 'invalid type';
const original = fs.readFileSync(CONFIG, 'utf8');
const ORIGINAL = JSON.parse(original);

/** Ejecuta cargo check y devuelve la salida combinada. */
function cargoOutput() {
  try {
    return execFileSync(
      'cargo',
      [
        '+stable-x86_64-pc-windows-gnu',
        'check',
        '--manifest-path',
        path.join(ROOT, 'src-tauri', 'Cargo.toml'),
      ],
      { cwd: ROOT, stdio: 'pipe', env: process.env, encoding: 'utf8' },
    );
  } catch (e) {
    return `${e.stdout ?? ''}${e.stderr ?? ''}`;
  }
}

const hasError = (out) => out.includes(PATTERN);

function withoutPath(obj, dotted) {
  const clone = JSON.parse(JSON.stringify(obj));
  const parts = dotted.split('.');
  let cur = clone;
  for (let i = 0; i < parts.length - 1; i++) {
    if (!cur || typeof cur !== 'object') return null;
    cur = cur[parts[i]];
  }
  if (!cur || typeof cur !== 'object') return null;
  const last = parts[parts.length - 1];
  if (!(last in cur)) return null;
  delete cur[last];
  return clone;
}

function listPaths(obj, prefix = '', depth = 0, out = []) {
  if (depth > 4 || !obj || typeof obj !== 'object') return out;
  for (const [key, value] of Object.entries(obj)) {
    const p = prefix ? `${prefix}.${key}` : key;
    out.push(p);
    if (value && typeof value === 'object' && !Array.isArray(value)) {
      listPaths(value, p, depth + 1, out);
    }
  }
  return out;
}

function listArrayItems(obj, prefix = '', depth = 0, out = []) {
  if (depth > 4 || !obj || typeof obj !== 'object') return out;
  for (const [key, value] of Object.entries(obj)) {
    const p = prefix ? `${prefix}.${key}` : key;
    if (Array.isArray(value)) {
      value.forEach((_, i) => out.push(`${p}[${i}]`));
    } else if (value && typeof value === 'object') {
      listArrayItems(value, p, depth + 1, out);
    }
  }
  return out;
}

function withoutArrayItem(obj, dotted) {
  const m = dotted.match(/^(.*)\[(\d+)\]$/);
  if (!m) return null;
  const clone = JSON.parse(JSON.stringify(obj));
  const parts = m[1].split('.');
  let cur = clone;
  for (let i = 0; i < parts.length - 1; i++) {
    if (!cur || typeof cur !== 'object') return null;
    cur = cur[parts[i]];
  }
  if (!cur || !Array.isArray(cur)) return null;
  const idx = Number(m[2]);
  if (idx >= cur.length) return null;
  cur.splice(idx, 1);
  return clone;
}

try {
  console.log(`▸ Buscando el error: "${PATTERN}"`);
  if (!hasError(cargoOutput())) {
    console.log('  El error no está presente.');
    process.exit(0);
  }
  console.log('  Error confirmado.\n');

  const paths = [...listPaths(ORIGINAL), ...listArrayItems(ORIGINAL)];

  for (const p of paths) {
    const modified = p.includes('[')
      ? withoutArrayItem(ORIGINAL, p)
      : withoutPath(ORIGINAL, p);
    if (!modified) continue;

    fs.writeFileSync(CONFIG, JSON.stringify(modified, null, 2));
    if (!hasError(cargoOutput())) {
      console.log(`  ✔ QUITANDO "${p}" el error desaparece  ← CULPABLE`);
    }
  }
} finally {
  fs.writeFileSync(CONFIG, original);
  console.log('▸ Config restaurado.');
}
