# Contribuyendo a MKS Ultimate WebOS

¡Gracias por tu interés en contribuir! Este documento explica cómo participar.

## Código de Conducta

Al participar te comprometes a mantener un ambiente respetuoso y constructivo. Ver [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Formas de Contribuir

- 🐛 **Reportar bugs** — abre un issue con pasos de reproducción
- 💡 **Proponer features** — usa *Discussion* para ideas grandes
- 🔧 **Enviar código** — fork → branch → PR
- 📖 **Mejorar docs** — README, Wiki, comentarios en código
- 🌍 **Traducir** — interfaz multi-idioma (ES/EN/PT)
- 🧪 **Probar en tu distro** — Ubuntu, Fedora, Arch, openSUSE, Zorin, Mint

## Setup de Desarrollo

```bash
# 1. Fork y clone
git clone https://github.com/TU-USUARIO/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS

# 2. Dependencias del sistema (Ubuntu/Debian)
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
                 librsvg2-dev libssl-dev libsqlite3-dev build-essential pkg-config

# 3. Toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install tauri-cli --version "^2.0"

# 4. Dependencias JS
npm ci

# 5. Ejecutar
npm run tauri:dev
```

## Estilo de Código

### Rust
```bash
cargo fmt --all          # formatear
cargo clippy -- -D warnings   # lint estricto
```

### TypeScript / React
```bash
npm run lint             # ESLint
npm run format           # Prettier
npm run check            # tsc --noEmit
```

### Convenciones
- **Comentarios en español** (consistente con el proyecto)
- **nombres de función**: `snake_case` (Rust) / `camelCase` (TS)
- **tipos explícitos** en APIs públicas de Rust
- **componentes React** con `React.FC` y props tipadas
- **comentarios JSDoc** en hooks y utilidades

## Commits

Usamos [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: añadir soporte para WebRTC en el navegador
fix: corregir漏水 de file handles en SFTP
docs: actualizar instrucciones de compilación
refactor!: migrar scanner a iteradores asíncronos
chore(deps): bump tauri to 2.1.0
```

Tipos: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.

## Pull Requests

1. **Branch**: `feat/mi-feature`, `fix/mi-bug`, etc.
2. **Commits** descriptivos y atómicos
3. **Tests** incluidos para nueva funcionalidad
4. **CI verde** — lint, clippy, tests, build
5. **Descripción** del PR: qué, por qué, cómo, capturas si aplica
6. Requiere **1 approval** de un maintainer

## Checklist antes de abrir PR

- [ ] `npm run lint` sin errores
- [ ] `npm run check` sin errores
- [ ] `cargo fmt --check` limpio
- [ ] `cargo clippy -- -D warnings` limpio
- [ ] `cargo test` pasa
- [ ] `npm run tauri:build` genera binario
- [ ] Probado en al menos 1 Linux + 1 Windows
- [ ] README actualizado si cambias comportamiento

## Roadmap

Consulta [Issues con label `roadmap`](https://github.com/mikesosacr/MKS-Ultimate-WebOS/labels/roadmap) y la sección Roadmap del README.

## Contacto

- Discord: [MKS Desktop Community](https://discord.gg/mks-desktop)
- GitHub Discussions: https://github.com/mikesosacr/MKS-Ultimate-WebOS/discussions
