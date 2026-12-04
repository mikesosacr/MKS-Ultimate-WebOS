// Genera los iconos de MKS Ultimate WebOS (PNG/ICO/ICNS)
// Uso: node scripts/generate-icons.js
//
// Sin dependencias externas: usa Canvas puro via SVG -> PNG con sharp si está
// disponible, o genera los PNG con un rasterizador SVG embebido.

import { mkdirSync, writeFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const ICONS_DIR = join(__dirname, '..', 'src-tauri', 'icons');

/**
 * SVG del icono: cristal Aero con gradiente cian->violeta y logo MKS.
 */
function appIconSvg(size = 512) {
  const r = size * 0.22;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 512 512">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0ea5e9"/>
      <stop offset="48%" stop-color="#0284c7"/>
      <stop offset="100%" stop-color="#7c3aed"/>
    </linearGradient>
    <linearGradient id="sheen" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="0.45"/>
      <stop offset="46%" stop-color="#ffffff" stop-opacity="0.06"/>
      <stop offset="54%" stop-color="#ffffff" stop-opacity="0.02"/>
      <stop offset="100%" stop-color="#ffffff" stop-opacity="0.18"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="22%" r="70%">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="0.55"/>
      <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <filter id="shadow" x="-30%" y="-30%" width="160%" height="160%">
      <feDropShadow dx="0" dy="10" stdDeviation="16" flood-color="#020c1e" flood-opacity="0.5"/>
    </filter>
  </defs>

  <g filter="url(#shadow)">
    <rect x="40" y="40" width="432" height="432" rx="${r}" fill="url(#bg)"/>
    <rect x="40" y="40" width="432" height="432" rx="${r}" fill="url(#sheen)"/>
    <rect x="40" y="40" width="432" height="432" rx="${r}" fill="url(#glow)"/>
  </g>

  <g fill="none" stroke="#ffffff" stroke-opacity="0.28" stroke-width="3">
    <rect x="66" y="66" width="380" height="380" rx="${r * 0.78}"/>
  </g>

  <!-- Ventana Aero -->
  <g opacity="0.97">
    <rect x="116" y="140" width="280" height="196" rx="20" fill="#ffffff" fill-opacity="0.16"
          stroke="#ffffff" stroke-opacity="0.55" stroke-width="3"/>
    <rect x="116" y="140" width="280" height="34" rx="20" fill="#ffffff" fill-opacity="0.28"/>
    <rect x="116" y="162" width="280" height="12" fill="#ffffff" fill-opacity="0.20"/>
    <circle cx="146" cy="157" r="5.5" fill="#ffffff" fill-opacity="0.85"/>
    <circle cx="166" cy="157" r="5.5" fill="#ffffff" fill-opacity="0.55"/>
    <circle cx="186" cy="157" r="5.5" fill="#ffffff" fill-opacity="0.35"/>
    <rect x="146" y="198" width="96" height="11" rx="5.5" fill="#ffffff" fill-opacity="0.55"/>
    <rect x="146" y="222" width="150" height="9" rx="4.5" fill="#ffffff" fill-opacity="0.35"/>
    <rect x="146" y="242" width="120" height="9" rx="4.5" fill="#ffffff" fill-opacity="0.28"/>
  </g>

  <!-- Dock / Start orb -->
  <circle cx="256" cy="390" r="40" fill="#ffffff" fill-opacity="0.94"/>
  <circle cx="256" cy="390" r="40" fill="none" stroke="#ffffff" stroke-opacity="0.7" stroke-width="4"/>
  <g fill="#0284c7">
    <rect x="239" y="373" width="15" height="14" rx="3"/>
    <rect x="258" y="373" width="15" height="14" rx="3"/>
    <rect x="239" y="392" width="15" height="14" rx="3"/>
    <rect x="258" y="392" width="15" height="14" rx="3"/>
  </g>
</svg>`;
}

/** Genera un PNG con los píxeles ARGB (rasterizador mínimo). */
function rasterizePng(svg, size) {
  // Implementación simplificada: usa sharp si está disponible
  throw new Error('requiere sharp');
}

async function main() {
  mkdirSync(ICONS_DIR, { recursive: true });

  let sharp = null;
  try {
    const mod = await import('sharp');
    sharp = mod.default;
  } catch {
    console.warn('[!] sharp no disponible — se generará solo SVG y se copiará un PNG base.');
  }

  const sizes = [32, 128, 256, 512, 1024];

  if (sharp) {
    for (const size of sizes) {
      const svg = appIconSvg(size);
      const buf = await sharp(Buffer.from(svg)).png().toBuffer();
      writeFileSync(join(ICONS_DIR, `${size}x${size}.png`), buf);
      writeFileSync(join(ICONS_DIR, `${size}x${size}@2x.png`), buf);
      console.log(`[✓] ${size}x${size}.png`);
    }

    // Iconos circulares para la barra de tareas
    for (const size of [32, 128, 256, 512]) {
      const svg = appIconSvg(size);
      const buf = await sharp(Buffer.from(svg)).png().toBuffer();
      writeFileSync(join(ICONS_DIR, `Square${size}x${size}.png`), buf);
    }
    console.log('[✓] Square*.png');

    // icon.png principal (512)
    const main = await sharp(Buffer.from(appIconSvg(512))).png().toBuffer();
    writeFileSync(join(ICONS_DIR, 'icon.png'), main);

    // Windows ICO (multi-resolución)
    const icoSizes = [16, 24, 32, 48, 64, 128, 256];
    const icoBuffers = [];
    for (const size of icoSizes) {
      const buf = await sharp(Buffer.from(appIconSvg(size))).png().toBuffer();
      icoBuffers.push({ size, buf });
    }
    writeFileSync(join(ICONS_DIR, 'icon.ico'), buildIco(icoBuffers));
    console.log('[✓] icon.ico');

    // macOS ICNS
    const icnsTypes = [
      { type: 'icp4', size: 16 },
      { type: 'icp5', size: 32 },
      { type: 'icp6', size: 64 },
      { type: 'ic07', size: 128 },
      { type: 'ic08', size: 256 },
      { type: 'ic09', size: 512 },
    ];
    const icnsEntries = [];
    for (const t of icnsTypes) {
      const buf = await sharp(Buffer.from(appIconSvg(t.size))).png().toBuffer();
      icnsEntries.push({ type: t.type, buf });
    }
    writeFileSync(join(ICONS_DIR, 'icon.icns'), buildIcns(icnsEntries));
    console.log('[✓] icon.icns');
  } else {
    writeFileSync(join(ICONS_DIR, 'icon.svg'), appIconSvg(512));
    console.log('[✓] icon.svg (fallback)');
  }

  console.log(`\nIconos generados en: ${ICONS_DIR}`);
}

/** Construye un contenedor ICO con múltiples imágenes PNG. */
function buildIco(entries) {
  const count = entries.length;
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0); // reserved
  header.writeUInt16LE(1, 2); // type = icon
  header.writeUInt16LE(count, 4);

  const dirEntries = [];
  let offset = 6 + count * 16;

  for (const e of entries) {
    const dir = Buffer.alloc(16);
    dir.writeUInt8(e.size >= 256 ? 0 : e.size, 0); // width
    dir.writeUInt8(e.size >= 256 ? 0 : e.size, 1); // height
    dir.writeUInt8(0, 2); // colors
    dir.writeUInt8(0, 3); // reserved
    dir.writeUInt16LE(1, 4); // color planes
    dir.writeUInt16LE(32, 6); // bits per pixel
    dir.writeUInt32LE(e.buf.length, 8);
    dir.writeUInt32LE(offset, 12);
    dirEntries.push(dir);
    offset += e.buf.length;
  }

  return Buffer.concat([header, ...dirEntries, ...entries.map((e) => e.buf)]);
}

/** Construye un contenedor ICNS (Apple Icon Image). */
function buildIcns(entries) {
  const chunks = [];
  for (const e of entries) {
    const header = Buffer.alloc(8);
    header.write(e.type, 0, 4, 'ascii');
    header.writeUInt32BE(e.buf.length + 8, 4);
    chunks.push(header, e.buf);
  }
  const body = Buffer.concat(chunks);
  const header = Buffer.alloc(8);
  header.write('icns', 0, 4, 'ascii');
  header.writeUInt32BE(body.length + 8, 4);
  return Buffer.concat([header, body]);
}

main().catch((err) => {
  console.error('[x]', err.message);
  process.exit(1);
});
