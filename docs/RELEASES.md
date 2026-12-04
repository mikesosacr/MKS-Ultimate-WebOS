# Guía de Releases y Firma de Código

## 🔐 Secrets de GitHub Actions

Configura estos secrets en **Settings → Secrets and variables → Actions → New repository secret**:

### Firmado de updates (obligatorio para auto-actualización)

| Secret | Descripción | Cómo obtenerlo |
|--------|-------------|----------------|
| `TAURI_SIGNING_PRIVATE_KEY` | Clave privada Ed25519 (base64) | `cargo tauri signer generate -w ~/.tauri/mks.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Passphrase de la clave | La que elegiste al generarla |

Generar el par de claves:

```bash
# Instalar tauri-cli si no lo tienes
cargo install tauri-cli --version "^2.0"

# Generar el par (guarda el .key en un lugar seguro)
cargo tauri signer generate -w ~/.tauri/mks.key
# Te pedirá una contraseña — guárdala en tu gestor de contraseñas

# Ver la clave pública (esta va en tauri.conf.json → updater.pubkey)
cargo tauri signer generate -w ~/.tauri/mks.key --ci | grep "pubkey" 
```

Exportar el secret para GitHub:

```bash
# Linux/macOS
base64 -w0 ~/.tauri/mks.key | pbcopy   # macOS
base64 -w0 ~/.tauri/mks.key | xclip -sel clip  # Linux

# O manualmente: abro el archivo, copio su contenido base64
base64 -w0 ~/.tauri/mks.key
```

> ⚠️ **NUNCA** subas `~/.tauri/mks.key` al repositorio ni lo compartas. Solo el base64 va como secret.

### Firma Windows (Authenticode)

| Secret | Descripción |
|--------|-------------|
| `WINDOWS_CERTIFICATE` | Certificado `.pfx` en base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | Password del `.pfx` |

```bash
# Convertir a base64
base64 -w0 cert.pfx > cert.b64
```

Y en `tauri.conf.json`:

```json
"windows": {
  "signCommand": "%SIGNTOOL% sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /f %CERTIFICATE% /p %CERTIFICATE_PASSWORD% %1"
}
```

### Firma macOS (Developer ID + Notarization)

| Secret | Descripción |
|--------|-------------|
| `APPLE_CERTIFICATE` | Cert `.p12` en base64 |
| `APPLE_CERTIFICATE_PASSWORD` | Password del `.p12` |
| `APPLE_ID` | Apple ID para notarización |
| `APPLE_TEAM_ID` | Team ID (10 caracteres) |
| `APPLE_PASSWORD` | App-specific password |

```bash
# Obtener el Team ID
xcrun notarytool history --apple-id "tu@apple.com" | head

# Generar app-specific password
# https://appleid.apple.com → Sign-In & Security → App-Specific Passwords
```

---

## 📦 Workflow de publicación

### 1. Preparar la versión

```bash
# Bump en los 3 archivos
npm version minor                    # package.json
# Editar src-tauri/Cargo.toml: version = "1.1.0"
# Editar src-tauri/tauri.conf.json: "version": "1.1.0"

# Actualizar pubkey del updater si regeneraste las claves
```

### 2. Commit y tag

```bash
git add -A
git commit -m "chore(release): v1.1.0"
git tag -a v1.1.0 -m "MKS Ultimate WebOS v1.1.0"
git push origin main --tags
```

### 3. Crear la release

```bash
gh release create v1.1.0 --generate-notes --title "MKS Ultimate WebOS v1.1.0"
```

Esto dispara el workflow `ci.yml` → job `release` → compila y sube artefactos.

### 4. Actualizar el updater endpoint

En `src-tauri/tauri.conf.json`:

```json
"updater": {
  "endpoints": [
    "https://github.com/mikesosacr/MKS-Ultimate-WebOS/releases/latest/download/latest.json"
  ],
  "pubkey": "TU_PUBKEY_AQUI",
  "dialog": true
}
```

Generar `latest.json` (lo hace el CI automáticamente si publicas los assets con el nombre correcto):

```bash
# Manual si hace falta
ACTION=create
WIRE=$ACTION.json
TAG=$(git tag -l | sort -V | tail -n1)
SIGNATURE=$(cat "${TAG}.sig" | base64 -w0)
jq -n -v "https://github.com/mikesosacr/MKS-Ultimate-WebOS/releases/download/${TAG}" -v "${SIGNATURE}" '{version:"'"${TAG}"'",platforms:[{signature:"'"${SIGNATURE}"'",url:"'"${BASE_URL}"'/MKS-Updater-'"${TAG}"'-x86_64-unknown-linux-gnu.AppImage.tar.gz"}]}' > $WIRE
```

---

## 🧪 Verificar la instalación

### Linux

```bash
chmod +x MKS-Ultimate-WebOS_1.1.0_amd64.deb
sudo dpkg -i MKS-Ultimate-WebOS_1.1.0_amd64.deb

# Verificar
mks-ultimate-webos --version
ls -la /usr/share/applications/mks-ultimate-webos.desktop
```

### Windows

```powershell
# Verificar firma
Get-AuthenticodeSignature .\MKS-Ultimate-WebOS_1.1.0_x64-setup.exe | Format-List
# Status debe ser: Valid
```

### macOS

```bash
# Verificar notarización
spctl -a -vvv -t install MKS-Ultimate-WebOS_1.1.0.dmg
# Debe mostrar: accepted, source=Notarized Developer ID
```

---

## 🐛 Problemas comunes

### `Error: The updater signature is invalid`

La `pubkey` en `tauri.conf.json` no corresponde a la clave privada del secret. Regenera ambas y actualiza.

### `tauri signer generate` pide un nombre

Usa `-w ~/.tauri/mks.key` para indicar la ruta. El nombre por defecto es `tauri-private.key`.

### El workflow falla en `signCommand` (Windows)

Verifica que el secret `WINDOWS_CERTIFICATE` sea el `.pfx` en **base64**, no binario crudo.

### La release no tiene assets

El job `release` requiere que `build-linux`, `build-windows`, `build-macos` y `build-arm64` terminen bien. Revisa la pestaña **Actions** del workflow.

### macOS: `notarytool` rechaza

El binario debe firmarse **antes** de submeterlo:

```bash
codesign --deep --force --options runtime --sign "Developer ID Application: ..." app/
xcrun notarytool submit file.dmg --apple-id ... --team-id ... --password ... --wait
xcrun stapler staple file.dmg
```
