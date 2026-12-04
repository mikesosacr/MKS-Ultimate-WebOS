# Terminal MKS

Terminal con **PTY verdadero** (no simulación). Usa `portable-pty` en Rust para crear un pseudo-terminal real del sistema operativo, y `xterm.js` en el frontend para renderizarlo.

## 🖥️ Shells soportados

El shell por defecto se detecta automáticamente:

| SO | Prioridad de detección |
|----|----------------------|
| **Windows** | `wsl.exe` → `powershell.exe` (7+ si está en PATH) → `cmd.exe` |
| **Linux** | `$SHELL` del usuario → `/bin/bash` |
| **macOS** | `$SHELL` del usuario → `/bin/zsh` |

### WSL en Windows

Si tienes WSL instalado, se usa automáticamente. Esto te da el ecosystem Linux completo:

```bash
sudo apt install ripgrep fd bat eza zoxide fzf
```

## 🎨 Temas

| Tema | Descripción |
|------|-------------|
| **Dark** | Fondo `#070b14`, acento cian `#38bdf8` |
| **Solarized Dark** | El clásico de精确 bajo contraste |
| **Dracula** | Morado/rosa sobre `#282a36` |
| **Nord** | Paleta fría norteña sobre `#2e3440` |
| **Custom** | Definido por el usuario vía CSS variables |

Configura el tema en `Configuración → Terminal → Tema`.

## ⌨️ Atajos de teclado

### Globales de la terminal

| Atajo | Acción |
|-------|--------|
| `Ctrl+Shift+T` | Nueva pestaña |
| `Ctrl+Shift+W` | Cerrar pestaña actual |
| `Ctrl+PageUp` | Pestaña anterior |
| `Ctrl+PageDown` | Pestaña siguiente |
| `Ctrl+L` | Limpiar terminal |
| `Ctrl+Shift+C` | Copiar selección |
| `Ctrl+Shift+V` | Pegar desde portapapeles |
| `Ctrl+Shift+P` | Paleta de comandos |
| `Ctrl+Plus` | Ampliar fuente |
| `Ctrl+Minus` | Reducir fuente |
| `Ctrl+0` | Reiniciar fuente a 13px |
| `F11` | Pantalla completa |

### Paleta de comandos

`Ctrl+Shift+P` abre una paleta estilo VS Code con búsqueda fuzzy:

```
Nueva pestaña          Ctrl+Shift+T
Cerrar pestaña         Ctrl+Shift+W
Limpiar terminal       Ctrl+L
Copiar selección       Ctrl+Shift+C
Pegar                  Ctrl+Shift+V
Dividir horizontal     Ctrl+Shift+H
Dividir vertical       Ctrl+Shift+V
Pantalla completa      F11
```

## 📜 Características

### Scrollback
- **10,000 líneas** de historial por defecto (configurable hasta 100,000)
- Búsqueda integrada (addon `xterm-addon-search`)
- `Ctrl+Shift+F` o el botón de lupa para buscar en el scrollback

### Web links
Los enlaces en la salida se detectan automáticamente y son clicables (addon `xterm-addon-web-links`).

### Ligaduras de fuente
Con **JetBrains Mono** y ligaduras activadas, `=>` se renderiza como flecha, `!=` como desigualdad, etc.

### Cursor
Estilos disponibles: `block`, `underline`, `bar`. Con blink opcional.

## 🐚 Ejemplos de uso

### Instalar herramientas detectadas

```bash
sudo apt update && sudo apt install ripgrep fd-find bat
```

### Conectar a un VPS

```bash
ssh usuario@192.168.1.100 -p 22
# O usa el Gestor SSH integrado (terminal.html → ssh-manager.html)
```

### Túnel rápido

```bash
ssh -L 8080:localhost:80 usuario@vps
```

### Monitoreo en vivo

```bash
watch -n 1 'free -h && df -h / && uptime'
```

### Docker interactivo

```bash
docker ps
docker exec -it <container> bash
```

## 🐛 Diagnóstico

### El shell no arranca

```bash
echo $SHELL
ls -la /bin/bash /bin/zsh /usr/bin/fish
```

### Caracteres raros / acentos rotos

El PTY necesita `TERM` y `LANG` correctos:

```bash
echo $LANG   # debería ser algo como es_ES.UTF-8
export LANG=es_ES.UTF-8
```

Si tu distro no tiene el locale:

```bash
sudo locale-gen es_ES.UTF-8
sudo update-locale
```

### El scroll no funciona

Algunas apps (como `less` o los TUI de Docker) usan la aplicación de pantalla alternativa. Presiona `q` para salir, o usa `Ctrl+L` para forzar el redraw.

### Ctrl+C no corta

En algunos TUI se captura como tecla de aplicación. Envía `SIGINT` con el botón de la interfaz o escribe `exit` y presiona Enter.

## 💡 Tips

1. **Divide panes** para ver el servidor SSH y tus logs locales a la vez
2. **Búsqueda en scrollback** antes de hacer scroll manual
3. **Perfil de shell**: si usas `zsh`, instálalo y el autoscáner lo detectará
4. **Atajos de shell**: MKS respeta tu `.bashrc` / `.zshrc` exactamente
5. **SSH config**: crea `~/.ssh/config` con tus hosts, el terminal lo respeta
