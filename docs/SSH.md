# Cliente SSH y SFTP

El Gestor SSH de MKS Ultimate WebOS usa la librería Rust [`ssh2`](https://github.com/alexcrichton/ssh2-rs) — la misma base que usan libssh2 y PuTTY.

## 🔐 Autenticación

### Llave SSH (recomendado)

```bash
# Generar llave ED25519
ssh-keygen -t ed25519 -a 100 -C "mikesosacr@mks-webos"

# Copiar la pública al servidor
ssh-copy-id usuario@servidor

# Verificar
ssh -T usuario@servidor
```

En el formulario del Gestor SSH:
- **Ruta de la llave privada**: `~/.ssh/id_ed25519`
- **Passphrase**: opcional (si la llave tiene passphrase)

### Contraseña

- Autenticación por password
- Útil para VPS con usuarios root o de emergencia

### SSH Agent

Activa **Forward Agent** para reusar tu agente local:

```bash
ssh-add -l
```

Con Agent Forwarding habilitado, MKS delega la autenticación a tu agente local, así no necesitas subir la llave privada al servidor.

### X11 Forwarding

Para aplicaciones gráficas remotas (GIMP, VS Code Remote, xterm con X):

```bash
sudo apt install x11-apps
```

## 📁 SFTP

El explorador SFTP muestra el sistema de archivos remoto en modo grid.

### Operaciones disponibles

| Acción | Cómo |
|--------|------|
| Navegar | Doble clic en una carpeta |
| Subir nivel | Botón `↑ Subir` o `..` |
| Descargar | Seleccionar + botón `⬇ Descargar` |
| Subir archivo | Botón `⬆ Subir` → elegir archivo local |
| Nuevo archivo | Botón `📄` → nombre |
| Nueva carpeta | Botón `📁` → nombre |
| Eliminar | Seleccionar + botón `🗑` (usa `rm -rf` remoto) |
| Refrescar | Botón `↻` |

### Permisos y owners

El grid muestra:

- **Tamaño** de archivos
- **Fecha de modificación**
- **Permisos** (`rwxr-xr-x`) en el detalle
- **Owner/group** por UID/GID

## 🔀 Túneles (Port Forwarding)

### Local Forward (`-L`)

Accede a un servicio remoto como si fuera local.

```
┌──────────┐      SSH       ┌──────────────┐
│ Tu PC    │ ─────────────► │ VPS          │
│ localhost│  :8080         │ localhost:80 │
│ :8080    │                │ (nginx)      │
└──────────┘                └──────────────┘
```

En el Gestor:
1. Pestaña **Túneles**
2. **Túnel Local**: puerto local `8080`, host remoto `localhost`, puerto remoto `80`
3. Navega a `http://localhost:8080`

### Remote Forward (`-R`)

Expone un servicio local al servidor remoto.

```
┌──────────────┐      SSH       ┌──────────┐
│ Tu PC        │ ◄───────────── │ VPS      │
│ localhost:3000│                │ :8080 →  │
└──────────────┘                │ tu PC    │
                                └──────────┘
```

En el Gestor:
1. **Túnel Remoto**: puerto remoto `8080`, host local `localhost`, puerto local `3000`
2. Desde el VPS: `curl http://localhost:8080`

### Casos de uso comunes

| Escenario | Configuración |
|-----------|--------------|
| DB remota (Postgres en VPS) | `-L 5432:localhost:5432` → `psql -h localhost -p 5432` |
| Admin de nginx | `-L 8080:localhost:80` → navegador |
| Jupyter remoto | `-L 8888:localhost:8888` |
| VNC | `-L 5901:localhost:5901` |
| Debug de microservicios | `-L 3000:10.0.0.5:3000` |

## 📋 Gestión de hosts

### Guardar y reutilizar

Los hosts se guardan en el store de Tauri (`~/.config/com.mks.ultimate.webos/`).

### Importar / Exportar

El botón **Exportar** genera un JSON con todos los hosts (incluyendo rutas de llave, **sin contraseñas**).

El botón **Importar** carga un JSON existente.

### Usar `~/.ssh/config`

Si ya tienes `~/.ssh/config` con tus hosts:

```
Host mi-vps
    HostName 192.168.1.100
    User ubuntu
    Port 22
    IdentityFile ~/.ssh/id_ed25519
```

El terminal nativo respeta este archivo automáticamente. El Gestor SSH visual usa su propia lista, pero puedes migrar manualmente.

## 🔎 Comandos remotos

La pestaña **Terminal** del Gestor ejecuta comandos con `exec` y captura stdout/stderr separados:

```bash
uname -a
df -h
docker ps --format "table {{.Names}}\t{{.Status}}"
sudo systemctl status nginx
journalctl -u nginx -n 50 --no-pager
```

El código de salida se muestra entre corchetes si no es 0.

## ⚠️ Seguridad

### Buenas prácticas

1. **Nunca** pegues contraseñas en el campo de password si puedes usar llaves
2. Usa **`~/.ssh/config`** con `StrictHostKeyChecking` apropiado
3. Desactiva el **Forward Agent** salvo que lo necesites
4. **Rota tus llaves** periódicamente
5. Usa **jump hosts** para bastion

### Hardening del servidor

```bash
# /etc/ssh/sshd_config
PasswordAuthentication no
PermitRootLogin no
AllowUsers ubuntu
```

### Verificar la huella del host

La primera conexión muestra la huella. Verifícala contra tu servidor:

```bash
ssh-keyscan -t ed25519 servidor
```

## 🐛 Diagnóstico

### `Permission denied (publickey)`

```bash
ssh-add -l
chmod 600 ~/.ssh/id_ed25519
chmod 700 ~/.ssh
```

### `Connection timed out`

```bash
ping -c 3 servidor
nc -zv servidor 22
sudo ufw allow 22/tcp
```

### `Host key verification failed`

```bash
ssh-keygen -R servidor
```

### SFTP lento con muchos archivos

El SFTP abre una sesión por directorio. Para transfers masivos usa `rsync`:

```bash
rsync -avz --progress -e ssh ./carpeta/ usuario@servidor:/ruta/destino/
```

### Túnel no conecta

```bash
ss -tlnp | grep 8080
ssh -v -L 8080:localhost:80 usuario@servidor
```
