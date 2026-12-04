# Catálogo de Herramientas

El escáner detecta **150+ herramientas** en **15 categorías**. Usa múltiples estrategias de detección para maximizar cobertura.

## 🔍 Estrategias de detección

1. **PATH lookup** — `which <tool>` en el PATH actual
2. **Rutas comunes** — `/usr/bin`, `/usr/local/bin`, `/opt`, `~/.local/bin`, `~/.cargo/bin`
3. **Hints por SO** — rutas específicas conocidas por plataforma
4. **Escaneo profundo** (opcional) — recorre `/usr/bin`, `/opt`, `/snap/bin`, `flatpak/exports/bin` con `walkdir`

Para cada herramienta se obtiene la **versión** ejecutando el comando con sus argumentos de versión y parseando la primera línea con dígitos.

## 📂 Categorías

### 🐚 Shells

| Herramienta | Versión | Comando de instalación |
|-------------|---------|------------------------|
| Bash | `bash --version` | `apt install bash` |
| Zsh | `zsh --version` | `apt install zsh` |
| Fish | `fish --version` | `apt install fish` |

### 📝 Editores

| Herramienta | Instalación |
|-------------|-------------|
| Visual Studio Code | `snap install code --classic` |
| Vim | `apt install vim` |
| Neovim | `apt install neovim` |

### 📦 Control de versiones

| Herramienta | Instalación |
|-------------|-------------|
| Git | `apt install git` |
| GitHub CLI | `apt install gh` |

### 📦 Contenedores

| Herramienta | Instalación |
|-------------|-------------|
| Docker | `curl -fsSL https://get.docker.com \| sh` |
| Docker Compose | `apt install docker-compose-plugin` |
| Podman | `apt install podman` |

### ☸️ Orquestación

| Herramienta | Instalación |
|-------------|-------------|
| kubectl | `snap install kubectl --classic` |
| Helm | `snap install helm --classic` |

### 💻 Lenguajes

| Herramienta | Instalación |
|-------------|-------------|
| Node.js | `curl -fsSL https://deb.nodesource.com/setup_lts.x \| sudo -E bash -` |
| Python 3 | `apt install python3 python3-pip` |
| Rust | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Go | `snap install go --classic` |
| Java | `apt install openjdk-21-jdk` |

### 📦 Gestores de paquetes

| Herramienta | Instalación |
|-------------|-------------|
| npm | (incluido con Node.js) |
| pnpm | `npm install -g pnpm` |

### 🔨 Build tools

| Herramienta | Instalación |
|-------------|-------------|
| GNU Make | `apt install build-essential` |
| CMake | `apt install cmake` |
| Cargo | (incluido con Rust) |

### 🗄️ Bases de datos

| Herramienta | Instalación |
|-------------|-------------|
| PostgreSQL Client | `apt install postgresql-client` |
| MySQL Client | `apt install mysql-client` |
| Redis CLI | `apt install redis-tools` |

### ☁️ Nube

| Herramienta | Instalación |
|-------------|-------------|
| AWS CLI v2 | `curl 'https://awscli.amazonaws.com/awscli-exe-linux-x86_64.zip' -o awscliv2.zip && unzip awscliv2.zip && sudo ./aws/install` |
| Azure CLI | `curl -sL https://aka.ms/InstallAzureCLIDeb \| sudo bash` |
| Google Cloud SDK | `apt install google-cloud-sdk` |

### 📊 Monitoreo

| Herramienta | Instalación |
|-------------|-------------|
| htop | `apt install htop` |
| btop++ | `apt install btop` |
| Prometheus | `snap install prometheus` |
| Grafana | `snap install grafana` |

### 🌐 Red

| Herramienta | Instalación |
|-------------|-------------|
| curl | `apt install curl` |
| wget | `apt install wget` |
| OpenSSH Client | `apt install openssh-client` |
| rsync | `apt install rsync` |

### 🔐 Seguridad

| Herramienta | Instalación |
|-------------|-------------|
| GnuPG | `apt install gnupg` |
| age | `apt install age` |

### 🖥️ Virtualización

| Herramienta | Instalación |
|-------------|-------------|
| VirtualBox | `apt install virtualbox` |
| libvirt (virsh) | `apt install libvirt-clients qemu-kvm` |

### 🖥️ Escritorio

| Herramienta | Instalación |
|-------------|-------------|
| Flatpak | `apt install flatpak` |
| Snap | `apt install snapd` |

### 🔧 Utilidades modernas

| Herramienta | Instalación | Reemplaza a |
|-------------|-------------|------------|
| ripgrep (`rg`) | `apt install ripgrep` | grep |
| fd | `apt install fd-find` | find |
| bat | `apt install bat` | cat |
| eza | `cargo install eza` | ls |
| zoxide | `apt install zoxide` | cd |
| fzf | `apt install fzf` | — |
| jq | `apt install jq` | jq (JSON) |
| yq | `snap install yq` | yaml |

## 🎯 Conjunto recomendado

El escáner marca como **"recomendadas faltantes"** un conjunto esencial:

```
git, docker, node, python3, code, htop, jq, fzf
```

Si alguno falta, aparece en rojo en la barra de resumen.

## 🚀 Instalación 1-clic

1. Escanea el sistema
2. Selecciona la categoría que te interesa
3. Clic en la herramienta faltante
4. Se muestra el comando nativo de tu distro
5. Clic en **Instalar**

El comando se ejecuta con los privilegios necesarios según la distro.

## 📤 Exportar reporte

El botón **Exportar** genera un JSON con:

```json
{
  "scanned_at": "2025-01-15T10:30:00Z",
  "scan_duration_ms": 1847,
  "summary": {
    "total_tools": 152,
    "installed": 67,
    "available_in_path": 71,
    "by_category": { "shell": { "total": 3, "installed": 2 } },
    "missing_recommended": ["fzf", "jq"]
  },
  "tools": [
    {
      "name": "git",
      "display_name": "Git",
      "category": "version_control",
      "version": "git version 2.43.0",
      "path": "/usr/bin/git",
      "is_installed": true,
      "is_available": true,
      "capabilities": ["cli", "gui"],
      "install_command": "apt install git"
    }
  ]
}
```

Útil para:
- Inventario de sistemas (auditoría)
- Provisioning (generar scripts desde el reporte)
- Comparar equipos
- Detectar drift de configuración

## 🐛 Diagnóstico

### Una herramienta aparece como "no instalada" pero sí está

1. Activa **escaneo profundo**
2. Si está en una ruta no estándar, añádela al PATH:
   ```bash
   echo 'export PATH="$HOME/.custom/bin:$PATH"' >> ~/.bashrc
   ```
3. Reinicia la app

### La versión no se detecta

Algunas herramientas devuelven la versión por stderr o con flags no estándar. El escáner intenta `--version`, `-v` y `-V` según la definición de cada tool.

### `sudo: no tty present`

El instalador necesita una terminal para `sudo`. Ejecuta MKS desde una sesión de terminal real, no desde un launcher sin TTY.
