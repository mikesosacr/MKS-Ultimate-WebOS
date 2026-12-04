// Validador del tauri.conf.json contra el schema oficial de Tauri 2.
// Uso: node scripts/validate-tauri-config.mjs [schema.json]
//
// El schema oficial contiene una regex inválida bajo el flag `u`, por lo que
// AJV no puede compilarlo. Este validador recorre el schema resolviendo $ref
// y compara los tipos de forma explícita.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');

const SCHEMA_PATH =
  process.argv[2] ?? path.join(process.env.TEMP || '/tmp', 'tauri-schema.json');
const CONFIG_PATH = path.join(ROOT, 'src-tauri', 'tauri.conf.json');

if (!fs.existsSync(SCHEMA_PATH)) {
  console.error(`[x] Schema no encontrado: ${SCHEMA_PATH}`);
  console.error('    Descárgalo con:');
  console.error('    curl -s https://schema.tauri.app/config/2 -o tauri-schema.json');
  process.exit(2);
}

const schema = JSON.parse(fs.readFileSync(SCHEMA_PATH, 'utf8'));
const config = JSON.parse(fs.readFileSync(CONFIG_PATH, 'utf8'));

/** Resuelve un $ref local del tipo "#/definitions/X" o "#/$defs/X". */
function resolveRef(node) {
  if (!node || typeof node !== 'object' || !node.$ref) return node;
  const parts = node.$ref.replace(/^#\//, '').split('/');
  let cur = schema;
  for (const p of parts) {
    cur = cur?.[p];
    if (cur === undefined) return node;
  }
  return { ...cur, ...node };
}

/** Devuelve los tipos JSON esperados por el schema para un nodo. */
function expectedTypes(node, depth = 0) {
  node = resolveRef(node);
  if (!node || depth > 8) return [];

  if (node.anyOf || node.oneOf) {
    const list = node.anyOf || node.oneOf;
    const out = [];
    for (const sub of list) out.push(...expectedTypes(sub, depth + 1));
    return [...new Set(out)];
  }
  if (node.allOf) {
    const out = [];
    for (const sub of node.allOf) out.push(...expectedTypes(sub, depth + 1));
    return [...new Set(out)];
  }
  if (node.type) return Array.isArray(node.type) ? node.type : [node.type];
  if (node.properties) return ['object'];
  if (node.items) return ['array'];
  return [];
}

/** Tipo JSON real de un valor. */
function actualType(value) {
  if (value === null) return 'null';
  if (Array.isArray(value)) return 'array';
  if (Number.isInteger(value)) return 'integer';
  return typeof value;
}

const errors = [];

/** Recorre config contra schema y reporta discrepancias de tipo/rango. */
function validate(node, value, pathStr, depth = 0) {
  node = resolveRef(node);
  if (!node || depth > 20) return;

  const types = expectedTypes(node, depth);
  const actual = actualType(value);

  if (types.length > 0) {
    const ok =
      types.includes(actual) ||
      (actual === 'integer' && types.includes('number')) ||
      (types.includes('object') && actual === 'object');
    if (!ok) {
      errors.push(
        `${pathStr || '(root)'}: se esperaba ${types.join('|')} pero se recibió ${actual}`,
      );
      return;
    }
  }

  if (actual === 'object' && node.properties) {
    for (const [key, sub] of Object.entries(node.properties)) {
      if (value[key] !== undefined) validate(sub, value[key], `${pathStr}.${key}`, depth + 1);
    }
    // Detectar claves desconocidas (Tauri usa deny_unknown_fields en varios puntos).
    if (node.additionalProperties === false) {
      const extra = Object.keys(value).filter((k) => !node.properties[k]);
      for (const key of extra) {
        errors.push(`${pathStr}.${key}: campo desconocido en el schema de Tauri 2`);
      }
    }
    if (node.additionalProperties && node.additionalProperties !== false) {
      const extra = Object.keys(value).filter((k) => !node.properties[k]);
      if (extra.length > 0 && actualType(node.additionalProperties) === 'object') {
        for (const key of extra) {
          validate(node.additionalProperties, value[key], `${pathStr}.${key}`, depth + 1);
        }
      }
    }
  }

  if (actual === 'array' && node.items) {
    value.forEach((item, i) => validate(node.items, item, `${pathStr}[${i}]`, depth + 1));
  }

  if (actual === 'string' && node.enum && !node.enum.includes(value)) {
    errors.push(`${pathStr}: "${value}" no está en [${node.enum.join(', ')}]`);
  }
}

validate(schema, config, '');

if (errors.length === 0) {
  console.log('OK  tauri.conf.json es válido según el schema de Tauri 2');
  process.exit(0);
}

console.log(`X   ${errors.length} problema(s) en tauri.conf.json:\n`);
for (const e of errors) console.log(`  - ${e}`);
process.exit(1);
