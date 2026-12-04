# Guía de Instalación

## 🐧 Linux (Automático — Recomendado)

El auto-instalador es **0-touch**: detecta tu distro, instala lo que falte, compila, registra la app y lanza un menú GUI.

```bash
curl -fsSL https://raw.githubusercontent.com/mikesosacr/MKS-Ultimate-WebOS/main/install-linux-auto.sh | bash
```

### Qué hace exactamente

1. **Detecta la distribución** (apt / dnf / pacman / zypper)
2. **Verifica prerrequisitos**: Rust 1.75+, Node.js 20+, Cargo, GCC, pkg-config, WebKitGTK 4.1, libayatana-appindicator3, librsvg2
3. **Instala lo que falte** automáticamente con el gestor de la distro
4. **Instala Rust** vía rustup (si falta) y **Node.js 20** vía fnm (si falta o es antiguo)
5. **Instala Tauri CLI 2.0** y **appimagetool**
6. **Clona** el repo en `~/.local/share/mks-ultimate-webos`
7. **Compila** frontend (Vite) + backend (Cargo/Tauri)
8. **Genera** AppImage / DEB / RPM y lo instala en `~/.local/bin/`
9. **Registra** la entrada `.desktop` y el icono (aparece en el menú de apps)
10. **Crea** el lanzador `mks-webos-installer` con menú interactivo de 10 opciones
11. **Verifica** la instalación y muestra el resumen final

### Distros soportados

| Distribución | Gestor | Paquetes clave |
|--------------|--------|----------------|
| Ubuntu 22.04+ | apt | `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev` |
| Debian 12+ | apt | ídem |
| Linux Mint 21+ | apt | ídem |
| Zorin OS 17+ | apt | ídem |
| Pop!_OS 22.04+ | apt | ídem |
| elementary OS 8+ | apt | ídem |
| Fedora 38+ | dnf | `webkit2gtk4.1-devel`, `libayatana-appindicator-gtk3-devel` |
| RHEL / CentOS / Rocky / Alma 9+ | dnf | ídem |
| Arch / Manjaro / EndeavourOS | pacman | `webkit2gtk-4.1`, `libayatana-appindicator-gtk3` |
| openSUSE Leap 15.5+ | zypper | `webkit2gtk-4_1-devel` |

### Post-instalación

```bash
# Menú GUI interactivo
mks-webos-installer

# Inicio directo
mks-ultimate-webos

# Ventana específica
mks-ultimate-webos --new-browser
mks-ultimate-webos --new-terminal
mks-ultimate-webos --ssh-manager
mks-ultimate-webos --tool-scanner
mks-ultimate-webos --installer
```

---

## 🐧 Linux (Manual)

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

# 4. Clonar y compilar
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS
npm ci
npm run tauri:build

# 5. Instalar el AppImage generado
cp src-tauri/target/release/bundle/appimage/*.AppImage ~/.local/bin/
```

---

## 🪟 Windows

### Prerrequisitos

1. **Visual Studio Build Tools 2022** — workload "Desarrollo de escritorio con C++"
2. **WebView2 Runtime** (incluido en Windows 11, instalable en Windows 10)
3. **Node.js 20 LTS** — https://nodejs.org
4. **Rust** — `winget install Rustlang.Rust`
5. **NSIS 3** (instalador) — `winget install NSIS.NSIS`
6. **WiX Toolset 4** (opcional, MSI) — `winget install wixtoolset.wix`

### Compilar

```powershell
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS
npm ci
npm run tauri:build
```

**Salida:**
```
src-tauri\target\release\bundle\nsis\MKS Ultimate WebOS_1.0.0_x64-setup.exe
src-tauri\target\release\bundle\msi\MKS Ultimate WebOS_1.0.0_x64_en-US.msi
```

### Compilar solo un formato

```powershell
npm run tauri:build -- --bundles nsis    # solo NSIS
npm run tauri:build -- --bundles msi     # solo MSI
```

---

## 🍎 macOS

### Prerrequisitos

```bash
xcode-select --install          # Command Line Tools
brew install node@20
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install tauri-cli --version "^2.0"
```

### Compilar

```bash
git clone https://github.com/mikesosacr/MKS-Ultimate-WebOS.git
cd MKS-Ultimate-WebOS
npm ci
npm run tauri:build
```

**Salida:**
```
src-tauri/target/release/bundle/dmg/MKS Ultimate WebOS_1.0.0_x64.dmg
src-tauri/target/release/bundle/macos/MKS Ultimate WebOS.app
```

### Builds universales (Apple Silicon + Intel)

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run tauri:build -- --target universal-apple-darwin
```

### Firmar y notarizar

```bash
export APPLE_ID="tu@apple.com"
export APPLE_TEAM_ID="XXXXXXXXXX"
export APPLE_PASSWORD="contraseña-de-app-específica"
npm run tauri:build -- --target aarch64-apple-darwin
```

---

## 🐳 Docker (Linux)

```bash
docker build -t mks-ultimate-webos:latest .

docker run --rm -it \
  -e DISPLAY=$DISPLAY \
  -v /tmp/.X11-unix:/tmp/.X11-unix \
  -v $HOME/.config/mks-ultimate-webos:/root/.config/mks-ultimate-webos \
  --network host \
  mks-ultimate-webos:latest
```

---

## ❓ Resolución de problemas

### `error: linking with 'cc' failed` / `cannot find -lwebkit2gtk-4.1`

Falta WebKitGTK 4.1 (no 4.0):

```bash
sudo apt install libwebkit2gtk-4.1-dev
```

### `tauri-cli not found`

```bash
cargo install tauri-cli --version "^2.0"
source ~/.cargo/env
```

### `AppImage no se ejecuta` (FUSE)

```bash
sudo apt install libfuse2
./MKS-Ultimate-WebOS.AppImage --appimage-extract-and-run
```

### `WebView2 not found` (Windows Server / Windows 10 viejo)

https://developer.microsoft.com/microsoft-edge/webview2/

### `error while loading shared libraries: libwebkit2gtk-4.1.so.0`

```bash
sudo apt install libwebkit2gtk-4.1-0
```

### Permisos en `install-linux-auto.sh`

```bash
chmod +x install-linux-auto.sh
# o
bash install-linux-auto.sh
```
