# Generador de Instaladores

El Wizard de Instaladores (`installer.html`) crea paquetes nativos para cada plataforma desde una interfaz gráfica de 5 pasos.

## 🪜 Los 5 pasos

### Paso 1 — Información
- **Nombre** de la aplicación
- **Versión** (semver)
- **Descripción** corta
- **Autor**
- **Licencia** (MIT, Apache-2.0, GPL-3.0, Privativa…)
- **Sitio web**
- **Ejecutable principal** (ruta relativa a la raíz del proyecto)
- **Icono** (`.ico`, `.icns` o `.png`)

### Paso 2 — Plataformas

Selecciona para qué sistemas generar instaladores y en qué formato:

#### 🪟 Windows

| Formato | Herramienta | Resultado |
|---------|-------------|-----------|
| **NSIS** | `makensis` | `MKS Ultimate WebOS_1.0.0_x64-setup.exe` |
| **MSI** | WiX Toolset 4 | `MKS Ultimate WebOS_1.0.0_x64_en-US.msi` |

Opciones:
- Instalación **por máquina** (requiere admin) o **por usuario**
- Acceso directo en Escritorio
- Acceso en Menú Inicio
- Instalador con página de bienvenida personalizada (es-ES / en-US)

#### 🐧 Linux

| Formato | Herramienta | Resultado |
|---------|-------------|-----------|
| **AppImage** | `appimagetool` | `MKS-Ultimate-WebOS-1.0.0-x86_64.AppImage` |
| **DEB** | `dpkg-deb` | `mks_ultimate_webos_1.0.0_amd64.deb` |
| **RPM** | `rpmbuild` | `mks-ultimate-webos-1.0.0-1.x86_64.rpm` |
| **Snap** | `snapcraft` | `mks-ultimate-webos_1.0.0_amd64.snap` |

Dependencias declaradas automáticamente:

```
libwebkit2gtk-4.1-0, libayatana-appindicator3-1, librsvg2-common,
openssh-client, git, curl, wget
```

Recommends opcionales: `docker.io`, `kubectl`, `code`, `nodejs`, `python3`, `rustc`, `cargo`

#### 🍎 macOS

| Formato | Herramienta | Resultado |
|---------|-------------|-----------|
| **DMG** | `hdiutil` | `MKS Ultimate WebOS_1.0.0_x64.dmg` |
| **PKG** | `pkgbuild` | `MKS Ultimate WebOS_1.0.0.pkg` |

Opciones:
- Firmar con **Developer ID**
- Notarizar con Apple
- Bundle `.app` con `Info.plist` completo (LSMinimumSystemVersion, categoría, etc.)

### Paso 3 — Recursos

- Lista de archivos/carpetas a empaquetar
- El ejecutable principal se marca como **requerido**
- Dependencias del sistema (nombres de paquetes separados por coma)

### Paso 4 — Scripts

#### Post-instalación

Se ejecuta **después** de instalar. Ejemplo para systemd:

```bash
#!/bin/bash
set -e
# Crear usuario de servicio
sudo useradd -r -s /bin/false mks-webos
# Habilitar autostart
sudo systemctl --user enable mks-webos
# Actualizar cache de iconos
gtk-update-icon-cache -f /usr/share/icons/hicolor
```

#### Pre-desinstalación

Se ejecuta **antes** de desinstalar:

```bash
#!/bin/bash
set -e
# Detener servicios
sudo systemctl --user disable --now mks-webos
# Limpiar logs
rm -f ~/.local/state/mks-webos/*.log
```

### Paso 5 — Construir

- Directorio de salida (por defecto `./dist-installers`)
- Botón por cada combinación plataforma/formato seleccionada
- Barra de progreso en vivo
- Lista de artefactos generados al finalizar

## 🔧 Detalles técnicos por plataforma

### NSIS (Windows)

El script generado incluye:

- **Páginas**: Bienvenida → Licencia → Directorio → Opciones extra → Instalar → Finalizar
- **Selector de idioma** (Spanish / English)
- **Instalación por máquina** (`perMachine`) o por usuario
- **Desinstalador** completo con limpieza de registro
- **Protocolos personalizados** (`mks-webos://`)
- **Asociaciones de archivo** (`.mks`)

Página de opciones extra (de `resources/nsis/installer.nsh`):

```
[x] Crear acceso directo en el Escritorio
[x] Crear acceso en el Menú Inicio
[ ] Iniciar MKS WebOS al iniciar sesión
```

### WiX (MSI)

El template (`resources/wix/main.wxs`) genera:

- **UpgradeCode** para upgrades limpios
- **MajorUpgrade** con `afterInstallInitialize`
- **MediaTemplate** con CAB embebido
- **WixUI_Advanced** (permite elegir features)
- Componentes separados para shortcuts, autostart, protocolo y file association

### DEB (Linux)

Estructura generada:

```
mks-ultimate-webos-1.0.0/
├── DEBIAN/
│   ├── control       # Package, Version, Depends, Maintainer…
│   ├── postinst      # chmod +x, update-desktop-database, gtk-update-icon-cache
│   ├── prerm         # limpieza antes de desinstalar
│   └── postrm        # limpieza post-desinstalación
├── usr/
│   ├── bin/mks-ultimate-webos
│   └── share/
│       ├── mks-ultimate-webos/       # recursos
│       ├── applications/mks-ultimate-webos.desktop
│       └── icons/hicolor/256x256/apps/mks-ultimate-webos.png
```

### AppImage

Se construye un **AppDir** temporal:

```
MKS-Ultimate-WebOS.AppDir/
├── AppRun                    # script de arranque
├── mks-ultimate-webos.png    # icono raíz
└── usr/
    ├── bin/mks-ultimate-webos
    └── share/
        ├── applications/mks-ultimate-webos.desktop
        ├── icons/hicolor/256x256/apps/mks-ultimate-webos.png
        └── metainfo/mks-ultimate-webos.metainfo.xml
```

Luego `appimagetool` produce el `.AppImage` final. El AppDir temporal se elimina.

### RPM

El template genera un `.spec` con:

- Secciones `%prep`, `%build`, `%install`, `%preun`, `%postun`
- `Requires:` correctos por distro
- Scriptlets de actualización de cache de iconos

### DMG (macOS)

1. Se construye el bundle `MKS Ultimate WebOS.app` con `Contents/MacOS`, `Contents/Resources`, `Info.plist`
2. `hdiutil create -volname ... -srcfolder ... -format UDZO` genera el DMG
3. El bundle temporal se elimina

## 🔏 Firma de código

### Windows (Authenticode)

```bash
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /f cert.pfx /p PASSWORD file.exe
```

### macOS

```bash
codesign --deep --force --options runtime --sign "Developer ID Application: TU NOMBRE (XXXXXXXXXX)" MKS\ Ultimate\ WebOS.app
xcrun notarytool submit MKS-Ultimate-WebOS.dmg --keychain-profile AC_PROFILE --wait
xcrun stapler staple MKS-Ultimate-WebOS.dmg
```

### Linux

```bash
dpkg-signer --sign builder_key.gpg mks_ultimate_webos_1.0.0_amd64.deb
```

## 🐛 Diagnóstico

### NSIS: `makensis: command not found`

```bash
sudo apt install nsis       # Debian/Ubuntu
sudo dnf install nsis       # Fedora
```

### WiX: `candle.exe not found`

```bash
# Windows
choco install wixtoolset
```

### appimagetool: `AppImages require FUSE`

```bash
sudo apt install libfuse2
```

### DEB: `dpkg-deb: error building package`

```bash
chmod 755 DEBIAN/postinst DEBIAN/prerm DEBIAN/postrm
```

### macOS: `hdiutil: not found`

Solo funciona en macOS. Para generar DMG desde Linux necesitas una VM macOS o un runner de GitHub Actions con `macos-latest`.

### La app no arranca tras instalar

```bash
dpkg -c mks_ultimate_webos_1.0.0_amd64.deb
dpkg -L mks-ultimate-webos
journalctl -xe | grep -i mks
```
