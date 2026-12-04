# Guía de Desarrollo

## 🏗️ Setup

```bash
# 1. Dependencias del sistema (Ubuntu/Debian)
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
                 librsvg2-dev libssl-dev libsqlite3-dev build-essential pkg-config

# 2. Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install tauri-cli --version "^2.0"

# 3. Node.js 20
curl -fsSL https://fnm.vercel.app/install | bash -s -- --skip-shell
fnm install 20 && fnm default 20

# 4. Proyecto
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS
npm ci
npm run tauri:dev
```

## 📂 Mapa del código

```
src/                          # Backend Rust
├── main.rs                   # Entry point + registro de comandos Tauri
├── lib.rs                    # Re-exports públicos
├── terminal.rs               # PTY manager (portable-pty)
├── ssh.rs                    # SSH/SFTP (ssh2)
├── scanner.rs                # Escáner de herramientas
├── filesystem.rs             # FS nativo (tokio::fs)
├── browser.rs                # Gestor de WebView
├── installer.rs              # Generador de instaladores
├── system.rs                 # Monitor del sistema (sysinfo)
└── config.rs                 # Config persistente

src/                          # Frontend React
├── main.tsx                  # Entry point + listeners globales
├── components/
│   ├── Desktop.tsx           # Shell principal
│   ├── DesktopIcons.tsx      # Iconos con drag & drop
│   ├── WindowsLayer.tsx      # Ventanas con drag/resize/snap
│   ├── StartMenu.tsx         # Menú de inicio
│   ├── QuickSettings.tsx     # Panel de ajustes rápidos
│   ├── ContextMenu.tsx       # Menú contextual
│   ├── Dock.tsx              # Dock inferior
│   ├── SnapLayoutsPopover.tsx
│   ├── DockHoverPreview.tsx
│   ├── SelectionMarquee.tsx  # Lazo de selección
│   ├── SnapPreviewOverlay.tsx
│   └── Toaster.tsx           # Notificaciones
├── stores/
│   ├── desktopStore.ts       # Estado del escritorio (Zustand)
│   └── configStore.ts        # Configuración persistida (Zustand + persist)
├── hooks/useTauri.ts         # Hooks tipados para todos los comandos
├── utils/icons.ts            # Iconos SVG
└── styles/globals.css        # Variables CSS + Aero Glass

*.html                        # Ventanas independientes (multi-entry Vite)
├── index.html                # Desktop principal
├── browser.html
├── terminal.html
├── ssh-manager.html
├── tool-scanner.html
└── installer.html
```

## 🔌 Añadir un comando Tauri

### 1. Backend — `src/main.rs`

```rust
#[tauri::command]
async fn mi_comando(parametro: String) -> Result<String, String> {
    if parametro.is_empty() {
        return Err("Parámetro requerido".to_string());
    }
    Ok(format!("Procesado: {}", parametro))
}
```

### 2. Registrar en el handler

```rust
.invoke_handler(tauri::generate_handler![
    // ... existentes
    mi_comando,
])
```

### 3. Frontend — hook en `src/hooks/useTauri.ts`

```typescript
export function useMiComando() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const execute = useCallback(async (parametro: string) => {
    setLoading(true);
    setError(null);
    try {
      return await invoke<string>('mi_comando', { parametro });
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Error');
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  return { execute, loading, error };
}
```

### 4. Usar en un componente

```tsx
import { useMiComando } from '@/hooks/useTauri';

function MiComponente() {
  const { execute, loading } = useMiComando();

  return (
    <button onClick={() => execute('hola')} disabled={loading}>
      {loading ? 'Procesando…' : 'Ejecutar'}
    </button>
  );
}
```

## 🎨 Agregar una app al escritorio

### 1. Metadata en `src/stores/desktopStore.ts`

```typescript
const appMeta: Record<string, { name: string; desc: string }> = {
  // ... existentes
  miapp: { name: 'Mi App', desc: 'Descripción de mi app' },
};
```

### 2. Tamaño por defecto

```typescript
const defaultWindowSizes: Record<string, [number, number]> = {
  // ... existentes
  miapp: [720, 500],
};
```

### 3. Icono SVG en `src/utils/icons.ts`

```typescript
miapp: `<svg viewBox="0 0 36 36" class="w-7 h-7">
  <rect x="4" y="4" width="28" height="28" rx="7" fill="#10b981"/>
  <path d="M12 18h12M18 12v12" stroke="#fff" stroke-width="3" stroke-linecap="round"/>
</svg>`,
```

### 4. Añadir al dock

En `src/components/Desktop.tsx`:

```tsx
const pinnedApps = ['explorer', 'sysmon', 'media', 'terminal', 'notepad',
                    'calculator', 'paint', 'viewer', 'settings', 'miapp'];
```

## 🎨 Sistema de temas

### Variables CSS

Todas las superficiales del escritorio usan variables CSS definidas en `src/styles/globals.css`:

```css
:root {
  --accent: #0078d4;
  --accent-soft: rgba(0, 120, 212, 0.22);
  --accent-glow: rgba(56, 189, 248, 0.55);
  --glass-bg: rgba(242, 247, 255, 0.72);
  --glass-border: rgba(255, 255, 255, 0.78);
  --win-body: rgba(250, 252, 255, 0.90);
  --text-main: #0f172a;
  --text-muted: #475569;
  --surface-subtle: rgba(15, 23, 42, 0.05);
  --surface-hover: rgba(15, 23, 42, 0.09);
  --border-subtle: rgba(15, 23, 42, 0.12);
  --radius-win: 14px;
}

html.dark { /* valores oscuros */ }
```

### Cambiar el acento programáticamente

```typescript
document.documentElement.style.setProperty('--accent', accent.hex);
document.documentElement.style.setProperty('--accent-soft', accent.hex + '36');
document.documentElement.style.setProperty('--accent-glow', accent.glow);
```

### CSS personalizado por el usuario

`Configuración → Avanzado → CSS personalizado` permite inyectar CSS arbitrario. Se guarda en el store y se aplica en un `<style id="mks-custom-css">`.

## 🦀 Añadir un crate

```bash
cargo add nombre-del-crate
```

### Crates ya usados

| Crate | Uso |
|-------|-----|
| `portable-pty` | PTY real multiplataforma |
| `ssh2` + `openssl` | Cliente SSH/SFTP |
| `sysinfo` | CPU/RAM/disco/red/procesos |
| `tokio` | Runtime async |
| `serde` / `serde_json` | Serialización de comandos |
| `which` | Búsqueda en PATH |
| `walkdir` | Recorrido de directorios |
| `mime_guess` | Detección de tipo MIME |
| `uuid` | IDs de sesión/ventana |
| `chrono` | Fechas y tiempos |
| `directories` | Rutas de config del SO |

## 🧪 Testing

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings

npm run lint
npm run check
npm run format

npm run tauri:build
```

## 📤 Publicar una release

```bash
# 1. Bump de versión en package.json + Cargo.toml + tauri.conf.json
npm version minor

# 2. Commit y tag
git add -A
git commit -m "chore(release): v1.1.0"
git tag -a v1.1.0 -m "MKS Ultimate WebOS v1.1.0"
git push origin main --tags

# 3. Crear la release (dispara CI/CD)
gh release create v1.1.0 --generate-notes
```

El workflow `.github/workflows/ci.yml` compila automáticamente para:

- Linux x64 (AppImage, DEB, RPM)
- Linux ARM64 (AppImage, DEB, RPM)
- Windows x64 (NSIS, MSI)
- macOS x64 (DMG, PKG)
- macOS ARM64 (DMG, PKG)

Y publica los artefactos en la release.

## 🐛 Depuración

### Rust — logs

```bash
RUST_LOG=mks_ultimate_webos=debug npm run tauri:dev
```

### Frontend — DevTools

```bash
# Linux
export WEBKIT_DISABLE_COMPOSITING_MODE=1
# En la app: Ctrl+Shift+I o F12
```

### Tauri — window de debug

```typescript
// En main.rs setup()
if cfg!(debug_assertions) {
    let window = app.get_webview_window("main").unwrap();
    window.open_devtools();
}
```

### Inspector de WebView remoto (Linux)

```bash
WEBKIT_INSPECTOR_SERVER=127.0.0.1:9222 npm run tauri:dev
# Luego en Chrome: chrome://inspect
```

## 📐 Convenciones

- **Comentarios en español** (consistente con el proyecto)
- **Rust**: `snake_case`, tipos explícitos en APIs públicas, `#[derive(Serialize)]` en todos los tipos que cruzan al frontend
- **TS**: `camelCase`, `interface` para objetos, `type` para unions, props siempre tipadas
- **CSS**: variables CSS para todo lo temático, nunca hardcodear colores
- **Commits**: [Conventional Commits](https://www.conventionalcommits.org/)

## 🔐 Permisos Tauri

Al añadir un comando que toque el sistema, revisa `tauri.conf.json` → `plugins.shell.allowlist` y `plugins.fs.allowlist`.

El `fs.allowlist` actual:

```json
{ "path": "$HOME/**", "read": true, "write": true },
{ "path": "$APPDATA/**", "read": true, "write": true },
{ "path": "/etc/**", "read": true },
{ "path": "/usr/**", "read": true },
{ "path": "/opt/**", "read": true },
{ "path": "/var/**", "read": true },
{ "path": "C:/**", "read": true, "write": false },
{ "path": "D:/**", "read": true, "write": true }
```

Añade rutas solo cuando sea necesario — least privilege.
