// Corrige automáticamente `src-tauri/capabilities/*.json`.
//
// Usa el mensaje de error de `tauri-build` ("Permission X not found, expected
// one of ...") para eliminar los permisos que no existen en la versión actual
// de los plugins, y vuelve a comprobar hasta que todo cuadre.
//
// Uso: node scripts/fix-capabilities.mjs

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const CAPS_DIR = path.join(ROOT, 'src-tauri', 'capabilities');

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

const capFiles = fs
  .readdirSync(CAPS_DIR)
  .filter((f) => f.endsWith('.json'))
  .map((f) => path.join(CAPS_DIR, f));

const originals = new Map(capFiles.map((f) => [f, fs.readFileSync(f, 'utf8')]));

try {
  for (let round = 1; round <= 30; round++) {
    const out = cargoOutput();

    const m = out.match(/Permission (\S+) not found, expected one of ([^\n]+)/);
    if (!m) {
      const other = out.match(/Permission[^\n]*not found[^\n]*/);
      console.log(
        other
          ? `✗ Error de permisos no reconocido:\n   ${other[0].slice(0, 300)}`
          : '✓ No quedan errores de permisos.',
      );
      break;
    }

    const bad = m[1];
    const valid = m[2]
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);

    console.log(`▸ Ronda ${round}: eliminando "${bad}"`);

    let removed = false;
    for (const file of capFiles) {
      const cfg = JSON.parse(fs.readFileSync(file, 'utf8'));
      if (!Array.isArray(cfg.permissions)) continue;

      const before = cfg.permissions.length;
      cfg.permissions = cfg.permissions.filter((p) => p !== bad);
      if (cfg.permissions.length !== before) {
        fs.writeFileSync(file, JSON.stringify(cfg, null, 2) + '\n');
        removed = true;
      }
    }

    if (!removed) {
      console.log(`✗ "${bad}" no está en las capabilities (probablemente viene de otro sitio).`);
      console.log(`   Permisos válidos: ${valid.slice(0, 20).join(', ')}…`);
      break;
    }
  }
} finally {
  console.log('\n▸ Capabilities finales:');
  for (const file of capFiles) {
    const cfg = JSON.parse(fs.readFileSync(file, 'utf8'));
    console.log(`   ${path.basename(file)}: ${cfg.permissions?.length ?? 0} permisos`);
  }
}
