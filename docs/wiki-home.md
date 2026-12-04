# MKS Ultimate WebOS — Documentación

Bienvenido a la documentación extendida del proyecto.

## 📑 Guías

| Guía | Contenido |
|------|-----------|
| [Instalación](INSTALACION.md) | Guías por plataforma (Linux/Windows/macOS) |
| [Terminal](TERMINAL.md) | Terminal PTY, shells, atajos y temas |
| [SSH y SFTP](SSH.md) | Cliente SSH, túneles y transferencia de archivos |
| [Herramientas](HERRAMIENTAS.md) | Catálogo de las 150+ herramientas detectadas |
| [Instaladores](INSTALADORES.md) | Generar AppImage, DEB, RPM, NSIS, MSI, DMG, PKG |
| [Atajos de teclado](ATAJOS.md) | Todos los atajos globales y por ventana |
| [Desarrollo](DESARROLLO.md) | Guía para desarrolladores y arquitectura |

## 🔗 Enlaces rápidos

- [Repositorio](https://github.com/mikesosacr/MKS-Ultimate-WebOS)
- [Releases](https://github.com/mikesosacr/MKS-Ultimate-WebOS/releases)
- [Issues](https://github.com/mikesosacr/MKS-Ultimate-WebOS/issues)
- [Discussions](https://github.com/mikesosacr/MKS-Ultimate-WebOS/discussions)
- [Auto-instalador Linux](https://raw.githubusercontent.com/mikesosacr/MKS-Ultimate-WebOS/main/install-linux-auto.sh)

## 📸 Arquitectura

```
┌─────────────────────────────────────────────┐
│  Ventana Principal (Desktop Shell)          │
│  ┌────────┐ ┌────────┐ ┌────────┐          │
│  │Explorer│ │SysMon  │ │ Paint  │  ...     │
│  └────────┘ └────────┘ └────────┘          │
├─────────────────────────────────────────────┤
│  Dock  │  Start Orb  │  Tray (reloj+peek)  │
└─────────────────────────────────────────────┘

Ventanas externas (WebView nativas):
  • browser.html     → WebView real + chrome
  • terminal.html    → xterm.js + PTY
  • ssh-manager.html → SFTP + túneles
  • tool-scanner.html→ Escáner de herramientas
  • installer.html   → Wizard de instaladores
```

## 🧱 Stack tecnológico

| Capa | Tecnología |
|------|-----------|
| Shell | Tauri 2.0 (Rust) |
| Frontend | React 18 + TypeScript + Vite |
| Estilos | Tailwind CSS 3 + variables CSS para Aero Glass |
| Estado | Zustand (persistido) |
| Terminal | xterm.js 5.3 + portable-pty 0.7 |
| SSH | ssh2 0.10 + OpenSSL |
| Monitor | sysinfo 0.30 |
| FS | tokio::fs + walkdir |
| Empaquetado | NSIS, WiX, appimagetool, dpkg-deb, rpmbuild, hdiutil |

## 📄 Licencia

MIT OR Apache-2.0
