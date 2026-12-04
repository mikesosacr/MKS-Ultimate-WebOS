# MKS Ultimate WebOS

> **Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment**

Un entorno de escritorio nativo multiplataforma que fusiona la estética clásica de **Aero Glass** (Windows Vista/7) con la ergonomía moderna de **Fluent Design** (Windows 11) y el pulido visual de **Zorin OS 18.1**. Construido con **Tauri 2.0** (Rust + WebView nativo) para máximo rendimiento y seguridad.

![MKS Ultimate WebOS](docs/screenshots/main.png)

---

## ✨ Características Principales

### 🎨 Interfaz Visual
- **Aero Glass auténtico**: Blur de fondo, reflexión diagonal, bordes biselados 14px
- **Temas Claro/Oscuro** con transiciones suaves
- **Luz Nocturna** programable (atardecer/amanecer o personalizada)
- **8 colores de acento** predefinidos (Zorin Blue, Teal, Fluent Violet, Amber, etc.)
- **Dock estilo Zorin 18.1** con aumento (magnification) y indicadores de apps activas
- **Botón Inicio orbital** luminoso clásico
- **Animaciones Fluidas** (60 FPS) con `prefers-reduced-motion`

### 🖥️ Gestión de Ventanas
- **Aero Snap**: Arrastrar a bordes/esquinas para ajustar
- **Snap Layouts** (Win+Z): 6 diseños predefinidos al pasar sobre maximizar
- **Aero Peek**: Pasar sobre "Mostrar escritorio" para ver a través de ventanas
- **Arrastre/Redimensionamiento** nativo con handles invisibles
- **Múltiples escritorios** virtuales (próximamente)

### 🌐 Navegador Web Real (`browser.html`)
- **WebView nativo** (WebView2 en Windows, WebKitGTK en Linux)
- **Pestañas reales** con aislamiento de procesos
- **Barra de direcciones** con autocompletado y seguridad HTTPS
- **Historial** persistente (10,000 entradas)
- **Favoritos** importar/exportar HTML
- **Extensiones** (API compatible con Chrome - próximamente)
- **Modo privado** con limpieza automática al cerrar

### ⌨️ Terminal PTY Real (`terminal.html`)
- **PTY verdadero** vía `portable-pty` (no simulación)
- **Shells detectados automáticamente**: bash, zsh, fish, PowerShell 7+, WSL
- **xterm.js** con addons: fit, web-links, search, unicode11
- **Temas**: Dark, Solarized Dark, Dracula, Nord, Personalizado
- **Pestañas múltiples** con división horizontal/vertical
- **Historial 10,000 líneas**, ligaduras de fuente, cursor configurable
- **Atajos**: Ctrl+Shift+T (nueva), Ctrl+Shift+W (cerrar), Ctrl+L (limpiar)

### 🔐 Cliente SSH Integrado (`ssh-manager.html`)
- **Gestión de hosts** con autenticación por llave/contraseña
- **SFTP visual**: Navegador de archivos remoto (grid/list), drag-and-drop
- **Túneles SSH**: Local Forward (-L) y Remote Forward (-R) con UI
- **Agent Forwarding** y **X11 Forwarding**
- **Prueba de conexión** antes de guardar
- **Importar/Exportar** configuraciones (JSON)
- **Múltiples sesiones** simultáneas con pestañas

### 🔍 Escáner de Herramientas (`tool-scanner.html`)
- **150+ herramientas** predefinidas en 15 categorías:
  - Shells, Editores, Git, Contenedores, Orquestación
  - Lenguajes (Node, Python, Rust, Go, Java)
  - Package Managers, Build Tools, Bases de Datos
  - Cloud (AWS, Azure, GCP), Monitoreo, Red, Seguridad
  - Virtualización, Escritorio, Utilidades modernas (bat, eza, fd, rg, fzf, zoxide)
- **Detección inteligente**: PATH, ubicaciones comunes, hints por OS
- **Escaneo profundo** opcional (walkdir en /usr/bin, /opt, etc.)
- **Instalación 1-clic** con comandos por distro (apt, pacman, dnf, winget, scoop)
- **Lanzar herramientas** directamente desde la UI
- **Exportar reporte** JSON

### 📦 Instalador Nativo Multiplataforma (`installer.html`)
- **Wizard visual** de 5 pasos: Info → Plataformas → Recursos → Scripts → Build
- **Windows**: NSIS (recomendado) y MSI (WiX) con firma opcional
- **Linux**: AppImage (universal), DEB (Ubuntu/Debian), RPM (Fedora/RHEL), Snap
- **macOS**: DMG (arrastrar) y PKG (sistema) con notarización
- **Scripts pre/post instalación** personalizables
- **Accesos directos** Escritorio y Menú Inicio/Aplicaciones
- **Asociaciones de archivo** y **protocolos personalizados**

### 📁 Sistema de Archivos Real
- **API nativa Rust** (tokio::fs) - sin limitaciones de File System Access API
- **Montaje de red**: CIFS/SMB (Linux), `net use` (Windows)
- **Búsqueda recursiva** con patrones glob
- **Metadatos completos**: permisos, owner, timestamps, inode
- **Operaciones atómicas**: copy, move, remove recursivo

### 📊 Monitor de Sistema (`sysmon`)
- **CPU**: Uso global + por núcleo, frecuencia, vendor, brand
- **Memoria**: RAM + Swap (usado, libre, disponible, %)
- **Discos**: Espacio, I/O, tipo FS, removibles
- **Red**: Interfaces, RX/TX, paquetes, errores, velocidad
- **Temperaturas**: CPU, GPU, placa base (lm-sensors / WMI)
- **Procesos**: Top 50 por CPU con PID, usuario, cmd, I/O
- **Tray icons** opcionales con alertas configurables

---

## 🚀 Inicio Rápido

### Prerrequisitos

| Herramienta | Versión Mínima | Notas |
|-------------|----------------|-------|
| **Rust** | 1.75+ | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| **Node.js** | 20+ | LTS recomendado |
| **npm** | 10+ | Incluido con Node.js |
| **Tauri CLI** | 2.0+ | `cargo install tauri-cli --version "^2.0"` |

**Windows adicional:**
- **NSIS 3** para instaladores: <https://nsis.sourceforge.io/Download>
- **WiX Toolset 4** para MSI (opcional)
- **Visual Studio Build Tools** 2022

**Linux adicional:**
- `libwebkit2gtk-4.1-dev` `libayatana-appindicator3-dev` `librsvg2-dev`
- `appimagetool` para AppImage: <https://github.com/AppImage/appimagetool/releases>
- `dpkg-deb`, `rpmbuild` para paquetes nativos

**macOS adicional:**
- Xcode Command Line Tools
- `hdiutil` (incluido en macOS)

### Instalación

```bash
# Clonar repositorio
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS

# Instalar dependencias
npm ci

# Desarrollo (hot reload)
npm run tauri:dev

# Producción
npm run tauri:build
```

### Scripts de Build

```bash
# Linux/macOS
chmod +x build.sh
./build.sh --target linux --profile release
./build.sh --target all --clean

# Windows PowerShell
.\build.ps1 -Target windows -Profile release
.\build.ps1 -Target all -Clean -Install
```

---

## 📁 Estructura del Proyecto

```
MKS-Ultimate-WebOS/
├── src/                          # Backend Rust
│   ├── main.rs                   # Entry point + comandos Tauri
│   ├── lib.rs                    # Exports públicos
│   ├── terminal.rs               # PTY manager (portable-pty)
│   ├── ssh.rs                    # SSH/SFTP client (ssh2)
│   ├── scanner.rs                # Tool scanner (150+ tools)
│   ├── filesystem.rs             # FS nativo (tokio::fs)
│   ├── browser.rs                # WebView manager
│   ├── installer.rs              # Installer builder
│   ├── system.rs                 # System monitor (sysinfo)
│   └── config.rs                 # Config persistence (tauri-plugin-store)
├── src-tauri/
│   ├── Cargo.toml                # Dependencias Rust
│   ├── tauri.conf.json           # Config Tauri (ventanas, plugins, bundle)
│   └── icons/                    # Iconos .ico, .icns, .png
├── src/                          # Frontend React + TypeScript
│   ├── main.tsx                  # Entry point
│   ├── components/               # Componentes UI (Desktop, Dock, Windows, etc.)
│   ├── stores/                   # Zustand stores (desktop, config)
│   ├── hooks/                    # Custom hooks (useTauri, useTerminal, useSsh, etc.)
│   ├── utils/                    # Utilidades (iconos SVG)
│   └── styles/                   # CSS global (Tailwind + variables CSS)
├── *.html                        # Páginas de ventanas separadas
│   ├── index.html                # Ventana principal (Desktop)
│   ├── browser.html              # Navegador WebView
│   ├── terminal.html             # Terminal PTY (xterm.js)
│   ├── ssh-manager.html          # Cliente SSH/SFTP
│   ├── tool-scanner.html         # Escáner de herramientas
│   └── installer.html            # Wizard de instaladores
├── resources/
│   └── browser-inject.js         # Script inyectado en WebView
├── build.ps1 / build.sh          # Scripts de build multiplataforma
├── package.json                  # Dependencias npm + scripts
├── vite.config.ts                # Config Vite (multi-entry)
├── tailwind.config.js            # Config Tailwind (tema MKS)
├── tsconfig.json                 # Config TypeScript
└── README.md                     # Este archivo
```

---

## 🔧 Configuración

### Variables de Entorno

```bash
# Desarrollo
TAURI_DEV=1                    # Habilita DevTools en WebView
RUST_LOG=mks_desktop=debug     # Logs detallados Rust
RUST_BACKTRACE=1               # Backtraces en panic

# Producción
TAURI_PLATFORM=windows|linux|macos
NODE_ENV=production
```

### Configuración de Usuario (`~/.config/com.mks.ultimate.webos/settings.json`)

```json
{
  "theme": "dark",
  "accent": { "id": "zorin-blue", "hex": "#0078d4", "glow": "rgba(56,189,248,0.55)" },
  "nightLight": { "enabled": false, "schedule": "sunset", "temperature": 3500 },
  "brightness": 100,
  "dockPosition": "bottom",
  "dockMagnification": true,
  "terminal": {
    "fontFamily": "JetBrains Mono",
    "fontSize": 13,
    "theme": "dracula"
  },
  "sshHosts": [
    {
      "id": "vps-prod",
      "name": "VPS Producción",
      "host": "192.168.1.100",
      "port": 22,
      "username": "ubuntu",
      "authType": "key",
      "keyPath": "~/.ssh/id_ed25519"
    }
  ]
}
```

---

## 🔐 Seguridad

- **CSP estricto**: Solo recursos locales + HTTPS permitidos
- **Capacidades Tauri**: Permisos granulares por plugin (fs, shell, process, etc.)
- **SSH**: Llaves almacenadas en OS keychain (Windows Credential Manager, libsecret, Keychain)
- **Sin telemetría** por defecto (opt-in en configuración)
- **Firma de código** soportada en build pipeline
- **Actualizaciones seguras** con claves Ed25519

---

## 📦 Distribución

### Instaladores Generados

| Plataforma | Formato | Tamaño aprox. | Requisitos |
|------------|---------|---------------|------------|
| **Windows** | NSIS `.exe` | ~8 MB | Windows 10 1903+, WebView2 Runtime |
| **Windows** | MSI `.msi` | ~12 MB | Windows 10+, WiX runtime |
| **Linux** | AppImage | ~15 MB | glibc 2.28+, WebKitGTK 4.1 |
| **Linux** | DEB `.deb` | ~10 MB | Ubuntu 22.04+, Debian 12+ |
| **Linux** | RPM `.rpm` | ~10 MB | Fedora 38+, RHEL 9+ |
| **Linux** | Snap | ~20 MB | snapd, confinement classic |
| **macOS** | DMG `.dmg` | ~12 MB | macOS 10.15+ |
| **macOS** | PKG `.pkg` | ~15 MB | macOS 10.15+ |

### Auto-actualización

Configurado en `tauri.conf.json`:
- Endpoint: `https://releases.mks-desktop.com/{{target}}/{{current_version}}`
- Verificación de firma Ed25519
- Canales: Stable, Beta, Nightly
- Descarga en background con notificación

---

## 🤝 Contribuir

```bash
# Fork & clone
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git

# Crear rama
git checkout -b feature/nueva-funcionalidad

# Desarrollar
npm run tauri:dev

# Tests
cargo test --manifest-path src-tauri/Cargo.toml
npm run lint

# Commit convencional
git commit -m "feat: añadir soporte para contenedores Podman"

# Push & PR
git push origin feature/nueva-funcionalidad
```

### Guías de Estilo
- **Rust**: `rustfmt` + `clippy` (configurado en `rust-toolchain.toml`)
- **TypeScript/React**: ESLint + Prettier + Tailwind CSS
- **Commits**: [Conventional Commits](https://www.conventionalcommits.org/)
- **PRs**: Requerir 1 approval + CI passing

---

## 🗺️ Roadmap

### v1.1 (Q1 2025)
- [ ] Múltiples escritorios virtuales
- [ ] Widgets de escritorio (clima, calendario, sistema)
- [ ] Soporte Wayland nativo (Linux)
- [ ] Extensiones de navegador (API Chrome)
- [ ] Sincronización de configuración (cloud/local)

### v1.2 (Q2 2025)
- [ ] Contenedores Docker/Podman UI integrada
- [ ] Kubernetes dashboard (kubectl + helm)
- [ ] Gestor de paquetes unificado (flatpak, snap, winget, scoop, brew)
- [ ] Acceso remoto (RDP, VNC, SPICE)
- [ ] IA local (Ollama integration)

### v2.0 (2025+)
- [ ] Kernel propio (Linux) / Subsystem (Windows)
- [ ] Compositor propio (Smithay/wgpu)
- [ ] Marketplace de apps nativas
- [ ] Soporte ARM64 nativo (Windows on Arm, Apple Silicon)

---

## 📄 Licencia

**MIT OR Apache-2.0** - Ver [LICENSE](LICENSE) para detalles.

```
Copyright (c) 2025 MKS Ultimate WebOS Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.
```

---

## 🙏 Agradecimientos

- **Tauri Team** - Framework increíble
- **Zorin OS Team** - Inspiración visual
- **Microsoft Fluent Design** - Guías de UX
- **xterm.js** - Terminal web real
- **ssh2** - Cliente SSH nativo
- **sysinfo** - Monitor de sistema multiplataforma
- **portable-pty** - PTY real en Rust
- **Comunidad Rust/TypeScript** - Ecosistema

---

## 📞 Soporte

- **Issues**: [GitHub Issues](https://github.com/mikesosacr/MKS-Ultimate-WebOS/issues)
- **Discusiones**: [GitHub Discussions](https://github.com/mikesosacr/MKS-Ultimate-WebOS/discussions)
- **Discord**: [MKS Desktop Community](https://discord.gg/mks-desktop)
- **Email**: support@mks-desktop.com

---

<div align="center">

**Hecho con ❤️ por el equipo MKS Desktop**

*Fusionando lo mejor de Aero, Fluent y Zorin en una experiencia nativa única*

</div>
