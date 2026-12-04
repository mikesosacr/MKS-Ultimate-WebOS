# MKS Ultimate WebOS — Wiki

Bienvenido a la wiki del proyecto. Aquí encontrarás documentación extendida de cada módulo.

## 📑 Páginas

- [[Instalación]] — Guías de instalación para cada plataforma
- [[Terminal]] — Terminal PTY, shells, atajos y temas
- [[SSH y SFTP]] — Cliente SSH, túneles y transferencia de archivos
- [[Herramientas]] — Catálogo completo de las 150+ herramientas detectadas
- [[Instaladores]] — Generar AppImage, DEB, RPM, NSIS, MSI, DMG, PKG
- [[Atajos de teclado]] — Todos los atajos globales y por ventana
- [[Desarrollo]] — Guía para desarrolladores

## 🔗 Enlaces rápidos

- [Repositorio](https://github.com/$repo)
- [Releases](https://github.com/$repo/releases)
- [Issues](https://github.com/$repo/issues)
- [Discussions](https://github.com/$repo/discussions)
- [Auto-instalador Linux](https://raw.githubusercontent.com/$repo/main/install-linux-auto.sh)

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

## 📄 Licencia

MIT OR Apache-2.0