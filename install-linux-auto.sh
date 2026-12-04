#!/bin/bash
# ==============================================================================
# MKS Ultimate WebOS - Auto-Installer para Linux
# Instala dependencias, compila y lanza el instalador GUI interactivo
# ==============================================================================

set -euo pipefail

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
MAGENTA='\033[0;35m'
NC='\033[0m'

# Configuración
REPO_URL="https://github.com/mikesosacr/MKS-Ultimate-WebOS.git"
REPO_BRANCH="main"
INSTALL_DIR="$HOME/.local/share/mks-ultimate-webos"
BUILD_DIR="$INSTALL_DIR/build"
DESKTOP_ENTRY_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
BIN_DIR="$HOME/.local/bin"

# Banner
show_banner() {
    clear
    echo -e "${CYAN}"
    cat << 'EOF'
    ╔═══════════════════════════════════════════════════════════════════╗
    ║                                                               ║
    ║     ███╗   ███╗ █████╗ ██████╗ ███████╗███████╗███████╗       ║
    ║     ████╗ ████║██╔══██╗██╔══██╗██╔════╝██╔════╝██╔════╝       ║
    ║     ██╔████╔██║███████║██████╔╝█████╗  ███████╗█████╗         ║
    ║     ██║╚██╔╝██║██╔══██║██╔══██╗██╔══╝  ╚════██║██╔══╝         ║
    ║     ██║ ╚═╝ ██║██║  ██║██║  ██║███████╗███████║███████╗       ║
    ║     ╚═╝     ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝       ║
    ║                                                               ║
    ║          ██╗    ██╗███████╗██████╗  █████╗ ████████╗          ║
    ║          ██║    ██║██╔════╝██╔══██╗██╔══██╗╚══██╔══╝          ║
    ║          ██║ █╗ ██║█████╗  ██████╔╝███████║   ██║             ║
    ║          ██║███╗██║██╔══╝  ██╔══██╗██╔══██║   ██║             ║
    ║          ╚███╔███╔╝███████╗██║  ██║██║  ██║   ██║             ║
    ║           ╚══╝╚══╝ ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝             ║
    ║                                                               ║
    ║              Auto-Installer para Linux v1.0.0                 ║
    ║              Aero Glass + Fluent + Zorin 18.1                 ║
    ╚══════════════════════════════════════════════════════════════════╝
EOF
    echo -e "${NC}"
}

# Logging
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[✓]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[⚠]${NC} $1"; }
log_error() { echo -e "${RED}[✗]${NC} $1"; }
log_step() { echo -e "${MAGENTA}[PASO]${NC} $1"; }

# Spinner
spinner() {
    local pid=$1
    local delay=0.1
    local spinstr='|/-\'
    while ps -p $pid > /dev/null 2>&1; do
        local temp=${spinstr#?}
        printf " [%c]  " "$spinstr"
        local spinstr=$temp${spinstr%"$temp"}
        sleep $delay
        printf "\b\b\b\b\b\b"
    done
    printf "    \b\b\b\b"
}

# Ejecutar con spinner
run_with_spinner() {
    local msg=$1
    shift
    echo -ne "${CYAN}$msg${NC}"
    "$@" &
    local pid=$!
    spinner $pid
    wait $pid
    local exit_code=$?
    if [ $exit_code -eq 0 ]; then
        echo -e " ${GREEN}✓${NC}"
    else
        echo -e " ${RED}✗${NC}"
        return $exit_code
    fi
}

# Detectar distribución
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO=$ID
        DISTRO_VERSION=$VERSION_ID
        DISTRO_NAME=$PRETTY_NAME
    else
        DISTRO="unknown"
        DISTRO_VERSION="unknown"
        DISTRO_NAME="Unknown Linux"
    fi
    log_info "Distribución detectada: $DISTRO_NAME ($DISTRO $DISTRO_VERSION)"
}

# Verificar si comando existe
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Verificar prerrequisitos
check_prerequisites() {
    log_step "Verificando prerrequisitos del sistema..."
    
    local missing=()
    local warnings=()
    
    # Rust
    if command_exists rustc; then
        local rust_version=$(rustc --version | cut -d' ' -f2)
        log_success "Rust: $rust_version"
        # Verificar versión mínima 1.75
        local major=$(echo $rust_version | cut -d'.' -f1)
        local minor=$(echo $rust_version | cut -d'.' -f2)
        if [ "$major" -lt 1 ] || ([ "$major" -eq 1 ] && [ "$minor" -lt 75 ]); then
            warnings+=("Rust versión antigua ($rust_version). Se recomienda 1.75+")
        fi
    else
        missing+=("rustc (Rust toolchain)")
    fi
    
    # Cargo
    if command_exists cargo; then
        log_success "Cargo: $(cargo --version | cut -d' ' -f2)"
    else
        missing+=("cargo")
    fi
    
    # Node.js
    if command_exists node; then
        local node_version=$(node --version)
        log_success "Node.js: $node_version"
        local major=$(echo $node_version | cut -d'.' -f1 | sed 's/v//')
        if [ "$major" -lt 20 ]; then
            warnings+=("Node.js versión antigua ($node_version). Se recomienda 20 LTS+")
        fi
    else
        missing+=("node (Node.js 20+)")
    fi
    
    # npm
    if command_exists npm; then
        log_success "npm: $(npm --version)"
    else
        missing+=("npm")
    fi
    
    # Git
    if command_exists git; then
        log_success "Git: $(git --version | cut -d' ' -f3)"
    else
        missing+=("git")
    fi
    
    # Herramientas de build
    if command_exists gcc; then
        log_success "GCC: $(gcc --version | head -1 | cut -d' ' -f3)"
    else
        missing+=("gcc (build-essential)")
    fi
    
    # pkg-config
    if command_exists pkg-config; then
        log_success "pkg-config: $(pkg-config --version)"
    else
        missing+=("pkg-config")
    fi
    
    # Dependencias GTK/WebKit
    local gtk_deps=("libwebkit2gtk-4.1-0" "libayatana-appindicator3-1" "librsvg2-common")
    for dep in "${gtk_deps[@]}"; do
        if dpkg -l | grep -q "^ii  $dep " 2>/dev/null || rpm -q "$dep" >/dev/null 2>&1; then
            log_success "$dep: instalado"
        else
            missing+=("$dep")
        fi
    done
    
    # Mostrar advertencias
    for warn in "${warnings[@]}"; do
        log_warn "$warn"
    done
    
    if [ ${#missing[@]} -gt 0 ]; then
        log_error "Faltan dependencias requeridas:"
        for dep in "${missing[@]}"; do
            echo -e "  ${RED}•${NC} $dep"
        done
        return 1
    fi
    
    log_success "Todos los prerrequisitos satisfechos"
    return 0
}

# Instalar dependencias según distro
install_dependencies() {
    log_step "Instalando dependencias del sistema..."
    
    case $DISTRO in
        ubuntu|debian|linuxmint|pop|elementary|zorin|kde-neon)
            run_with_spinner "Actualizando índices de paquetes..." \
                sudo apt-get update -qq
            
            run_with_spinner "Instalando dependencias de build..." \
                sudo apt-get install -y -qq \
                    build-essential \
                    pkg-config \
                    libssl-dev \
                    libsqlite3-dev \
                    libwebkit2gtk-4.1-dev \
                    libayatana-appindicator3-dev \
                    librsvg2-dev \
                    libgtk-3-dev \
                    libappindicator3-dev \
                    libsoup-3.0-dev \
                    curl \
                    wget \
                    file \
                    desktop-file-utils \
                    git
            ;;
        fedora|rhel|centos|rocky|almalinux)
            run_with_spinner "Instalando dependencias de build..." \
                sudo dnf install -y -q \
                    gcc \
                    gcc-c++ \
                    make \
                    pkg-config \
                    openssl-devel \
                    sqlite-devel \
                    webkit2gtk4.1-devel \
                    libayatana-appindicator-gtk3-devel \
                    librsvg2-devel \
                    gtk3-devel \
                    libappindicator-gtk3-devel \
                    libsoup3-devel \
                    curl \
                    wget \
                    file \
                    desktop-file-utils \
                    git
            ;;
        arch|manjaro|endeavouros|garuda)
            run_with_spinner "Instalando dependencias de build..." \
                sudo pacman -S --noconfirm --needed \
                    base-devel \
                    pkg-config \
                    openssl \
                    sqlite \
                    webkit2gtk-4.1 \
                    libayatana-appindicator-gtk3 \
                    librsvg \
                    gtk3 \
                    libappindicator-gtk3 \
                    libsoup3 \
                    curl \
                    wget \
                    file \
                    desktop-file-utils \
                    git
            ;;
        opensuse*)
            run_with_spinner "Instalando dependencias de build..." \
                sudo zypper install -y -q \
                    gcc \
                    gcc-c++ \
                    make \
                    pkg-config \
                    libopenssl-devel \
                    sqlite3-devel \
                    webkit2gtk-4_1-devel \
                    libayatana-appindicator-gtk3-devel \
                    librsvg-devel \
                    gtk3-devel \
                    libappindicator-gtk3-devel \
                    libsoup-3_0-devel \
                    curl \
                    wget \
                    file \
                    desktop-file-utils \
                    git
            ;;
        *)
            log_warn "Distribución no reconocida ($DISTRO). Intentando instalar dependencias genéricas..."
            log_warn "Es posible que necesites instalar manualmente:"
            echo "  - build-essential / base-devel"
            echo "  - pkg-config"
            echo "  - libssl-dev / openssl-devel"
            echo "  - libsqlite3-dev / sqlite-devel"
            echo "  - webkit2gtk-4.1-dev / webkit2gtk4.1-devel"
            echo "  - libayatana-appindicator3-dev / libayatana-appindicator-gtk3-devel"
            echo "  - librsvg2-dev / librsvg-devel"
            echo "  - libgtk-3-dev / gtk3-devel"
            ;;
    esac
    
    log_success "Dependencias del sistema instaladas"
}

# Instalar Rust si no está presente
install_rust() {
    if ! command_exists rustc; then
        log_step "Instalando Rust toolchain..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
        source "$HOME/.cargo/env"
        log_success "Rust instalado: $(rustc --version)"
    else
        log_success "Rust ya instalado: $(rustc --version)"
        # Actualizar si es versión antigua
        rustup update stable
    fi
    
    # Añadir target WebView2 para Windows (opcional)
    rustup target add x86_64-pc-windows-msvc 2>/dev/null || true
}

# Instalar Node.js via fnm si no está presente o versión antigua
install_nodejs() {
    if ! command_exists node || [ "$(node --version | cut -d'.' -f1 | sed 's/v//')" -lt 20 ]; then
        log_step "Instalando Node.js 20 LTS via fnm..."
        if ! command_exists fnm; then
            curl -fsSL https://fnm.vercel.app/install | bash -s -- --skip-shell
            export PATH="$HOME/.local/share/fnm:$PATH"
            eval "$(fnm env)"
        fi
        fnm install 20
        fnm default 20
        fnm use 20
        log_success "Node.js instalado: $(node --version)"
    else
        log_success "Node.js ya instalado: $(node --version)"
    fi
}

# Instalar Tauri CLI
install_tauri_cli() {
    if ! cargo install --list | grep -q "^tauri-cli "; then
        log_step "Instalando Tauri CLI..."
        cargo install tauri-cli --version "^2.0" --locked
        log_success "Tauri CLI instalado"
    else
        log_success "Tauri CLI ya instalado"
    fi
}

# Instalar appimagetool
install_appimagetool() {
    if ! command_exists appimagetool; then
        log_step "Instalando appimagetool..."
        local tmp_file=$(mktemp)
        wget -q "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage" -O "$tmp_file"
        chmod +x "$tmp_file"
        sudo mv "$tmp_file" /usr/local/bin/appimagetool
        log_success "appimagetool instalado"
    else
        log_success "appimagetool ya instalado"
    fi
}

# Clonar/actualizar repositorio
setup_repository() {
    log_step "Configurando repositorio..."
    
    mkdir -p "$INSTALL_DIR"
    
    if [ -d "$INSTALL_DIR/.git" ]; then
        log_info "Repositorio existente detectado, actualizando..."
        cd "$INSTALL_DIR"
        git fetch origin
        git reset --hard "origin/$REPO_BRANCH"
        git clean -fd
    else
        log_info "Clonando repositorio..."
        git clone --branch "$REPO_BRANCH" --depth 1 "$REPO_URL" "$INSTALL_DIR"
    fi
    
    log_success "Repositorio listo en: $INSTALL_DIR"
}

# Compilar proyecto
build_project() {
    log_step "Compilando MKS Ultimate WebOS..."
    
    cd "$INSTALL_DIR"
    
    # Instalar dependencias npm
    run_with_spinner "Instalando dependencias npm..." \
        npm ci --prefer-offline --no-audit --no-fund
    
    # Build frontend
    run_with_spinner "Construyendo frontend..." \
        npm run build
    
    # Build Tauri
    run_with_spinner "Construyendo aplicación Tauri (esto puede tardar varios minutos)..." \
        cargo tauri build --target x86_64-unknown-linux-gnu
    
    log_success "Compilación completada"
}

# Instalar aplicación
install_application() {
    log_step "Instalando aplicación..."
    
    local bundle_dir="$INSTALL_DIR/src-tauri/target/release/bundle"
    
    # Crear directorios
    mkdir -p "$BIN_DIR"
    mkdir -p "$DESKTOP_ENTRY_DIR"
    mkdir -p "$ICON_DIR"
    
    # Buscar AppImage (preferido para distribución)
    local appimage=$(find "$bundle_dir" -name "*.AppImage" -type f 2>/dev/null | head -1)
    local deb=$(find "$bundle_dir" -name "*.deb" -type f 2>/dev/null | head -1)
    local rpm=$(find "$bundle_dir" -name "*.rpm" -type f 2>/dev/null | head -1)
    
    if [ -n "$appimage" ]; then
        log_info "Instalando AppImage..."
        cp "$appimage" "$BIN_DIR/mks-ultimate-webos.AppImage"
        chmod +x "$BIN_DIR/mks-ultimate-webos.AppImage"
        
        # Crear symlink
        ln -sf "$BIN_DIR/mks-ultimate-webos.AppImage" "$BIN_DIR/mks-ultimate-webos"
        
        EXECUTABLE="$BIN_DIR/mks-ultimate-webos.AppImage"
        log_success "AppImage instalado en $BIN_DIR"
        
    elif [ -n "$deb" ] && command_exists dpkg; then
        log_info "Instalando paquete DEB..."
        sudo dpkg -i "$deb" || sudo apt-get install -f -y
        EXECUTABLE="mks-ultimate-webos"
        log_success "Paquete DEB instalado"
        
    elif [ -n "$rpm" ] && command_exists rpm; then
        log_info "Instalando paquete RPM..."
        sudo rpm -i "$rpm" || sudo dnf install -y "$rpm"
        EXECUTABLE="mks-ultimate-webos"
        log_success "Paquete RPM instalado"
        
    else
        log_error "No se encontró instalador válido (AppImage, DEB o RPM)"
        return 1
    fi
    
    # Copiar icono
    local icon_src=$(find "$bundle_dir" -name "*.png" -path "*/icons/*" 2>/dev/null | head -1)
    if [ -n "$icon_src" ]; then
        cp "$icon_src" "$ICON_DIR/mks-ultimate-webos.png"
        log_success "Icono instalado"
    fi
    
    # Crear archivo .desktop
    cat > "$DESKTOP_ENTRY_DIR/mks-ultimate-webos.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=MKS Ultimate WebOS
GenericName=Entorno de Escritorio Web
Comment=Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment
Exec=$EXECUTABLE %U
Icon=mks-ultimate-webos
Terminal=false
Categories=Utility;Development;System;
StartupNotify=true
StartupWMClass=MKS Ultimate WebOS
MimeType=x-scheme-handler/mks-webos;application/x-mks-webos;
Actions=new-window;new-terminal;new-browser;ssh-manager;tool-scanner;installer;

[Desktop Action new-window]
Name=Nueva Ventana
Exec=$EXECUTABLE --new-window

[Desktop Action new-terminal]
Name=Nueva Terminal
Exec=$EXECUTABLE --new-terminal

[Desktop Action new-browser]
Name=Nuevo Navegador
Exec=$EXECUTABLE --new-browser

[Desktop Action ssh-manager]
Name=Gestor SSH
Exec=$EXECUTABLE --ssh-manager

[Desktop Action tool-scanner]
Name=Escáner de Herramientas
Exec=$EXECUTABLE --tool-scanner

[Desktop Action installer]
Name=Instalador GUI
Exec=$EXECUTABLE --installer
EOF
    
    # Actualizar base de datos de aplicaciones
    update-desktop-database "$DESKTOP_ENTRY_DIR" 2>/dev/null || true
    gtk-update-icon-cache -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
    
    log_success "Aplicación instalada y registrada en el sistema"
}

# Crear script de lanzamiento del instalador GUI
create_gui_launcher() {
    log_step "Creando lanzador del instalador GUI..."
    
    cat > "$BIN_DIR/mks-webos-installer" <<'EOF'
#!/bin/bash
# MKS Ultimate WebOS - GUI Installer Launcher
# Lanza el instalador gráfico interactivo

set -euo pipefail

# Colores para terminal
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# Detectar ejecutable
find_executable() {
    local candidates=(
        "$HOME/.local/bin/mks-ultimate-webos.AppImage"
        "$HOME/.local/bin/mks-ultimate-webos"
        "/usr/bin/mks-ultimate-webos"
        "/opt/mks-ultimate-webos/mks-ultimate-webos"
        "$(which mks-ultimate-webos 2>/dev/null)"
    )
    
    for exe in "${candidates[@]}"; do
        if [ -x "$exe" ] || [ -f "$exe" ]; then
            echo "$exe"
            return 0
        fi
    done
    return 1
}

EXECUTABLE=$(find_executable)

if [ -z "$EXECUTABLE" ]; then
    echo -e "${RED}Error: MKS Ultimate WebOS no está instalado.${NC}"
    echo "Ejecuta primero el auto-instalador: curl -fsSL https://raw.githubusercontent.com/mikesosacr/MKS-Ultimate-WebOS/main/install-linux-auto.sh | bash"
    exit 1
fi

# Mostrar banner del instalador GUI
echo -e "${CYAN}"
cat << 'BANNER'
    ╔═══════════════════════════════════════════════════════════════════╗
    ║                                                               ║
    ║     ███╗   ███╗ █████╗ ██████╗ ███████╗███████╗███████╗       ║
    ║     ████╗ ████║██╔══██╗██╔══██╗██╔════╝██╔════╝██╔════╝       ║
    ║     ██╔████╔██║███████║██████╔╝█████╗  ███████╗█████╗         ║
    ║     ██║╚██╔╝██║██╔══██║██╔══██╗██╔══╝  ╚════██║██╔══╝         ║
    ║     ██║ ╚═╝ ██║██║  ██║██║  ██║███████╗███████║███████╗       ║
    ║     ╚═╝     ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝       ║
    ║                                                               ║
    ║          ██╗    ██╗███████╗██████╗  █████╗ ████████╗          ║
    ║          ██║    ██║██╔════╝██╔══██╗██╔══██╗╚══██╔══╝          ║
    ║          ██║ █╗ ██║█████╗  ██████╔╝███████║   ██║             ║
    ║          ██║███╗██║██╔══╝  ██╔══██╗██╔══██║   ██║             ║
    ║          ╚███╔███╔╝███████╗██║  ██║██║  ██║   ██║             ║
    ║           ╚══╝╚══╝ ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝             ║
    ║                                                               ║
    ║              Instalador GUI Interactivo v1.0.0                ║
    ║                                                               ║
    ╚══════════════════════════════════════════════════════════════════╝
BANNER
echo -e "${NC}"

echo -e "${GREEN}✓${NC} MKS Ultimate WebOS detectado en: ${BLUE}$EXECUTABLE${NC}"
echo ""

# Menú interactivo
show_menu() {
    echo -e "${CYAN}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${CYAN}     INSTALADOR GUI - SELECCIONA UNA OPCIÓN${NC}"
    echo -e "${CYAN}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "  ${GREEN}1)${NC} 🖥️  ${BLUE}Iniciar MKS Ultimate WebOS${NC}          (Entorno de escritorio completo)"
    echo -e "  ${GREEN}2)${NC} 🌐  ${BLUE}Abrir Navegador WebView${NC}              (Navegador nativo multi-pestaña)"
    echo -e "  ${GREEN}3)${NC} ⌨️  ${BLUE}Abrir Terminal PTY${NC}                    (Terminal real bash/zsh/fish)"
    echo -e "  ${GREEN}4)${NC} 🔐  ${BLUE}Gestor SSH/SFTP${NC}                       (Conexiones VPS, túneles)"
    echo -e "  ${GREEN}5)${NC} 🔍  ${BLUE}Escáner de Herramientas${NC}               (150+ tools, install 1-clic)"
    echo -e "  ${GREEN}6)${NC} 📦  ${BLUE}Wizard Instaladores${NC}                   (Crear .AppImage/.DEB/.RPM)"
    echo -e "  ${GREEN}7)${NC} ⚙️  ${BLUE}Configuración Avanzada${NC}                (Temas, atajos, red, etc.)"
    echo -e "  ${GREEN}8)${NC} 🔄  ${BLUE}Actualizar MKS WebOS${NC}                  (Git pull + rebuild)"
    echo -e "  ${GREEN}9)${NC} 🗑️  ${BLUE}Desinstalar completamente${NC}              (Limpieza total)"
    echo -e "  ${GREEN}0)${NC} ${RED}Salir${NC}"
    echo ""
}

# Ejecutar opción
run_option() {
    case $1 in
        1)
            echo -e "${GREEN}Iniciando MKS Ultimate WebOS...${NC}"
            exec "$EXECUTABLE"
            ;;
        2)
            echo -e "${GREEN}Abriendo Navegador WebView...${NC}"
            exec "$EXECUTABLE" --new-browser
            ;;
        3)
            echo -e "${GREEN}Abriendo Terminal PTY...${NC}"
            exec "$EXECUTABLE" --new-terminal
            ;;
        4)
            echo -e "${GREEN}Abriendo Gestor SSH...${NC}"
            exec "$EXECUTABLE" --ssh-manager
            ;;
        5)
            echo -e "${GREEN}Abriendo Escáner de Herramientas...${NC}"
            exec "$EXECUTABLE" --tool-scanner
            ;;
        6)
            echo -e "${GREEN}Abriendo Wizard de Instaladores...${NC}"
            exec "$EXECUTABLE" --installer
            ;;
        7)
            echo -e "${GREEN}Abriendo Configuración...${NC}"
            exec "$EXECUTABLE" --settings
            ;;
        8)
            update_mks_webos
            ;;
        9)
            uninstall_mks_webos
            ;;
        0)
            echo -e "${CYAN}¡Hasta luego!${NC}"
            exit 0
            ;;
        *)
            echo -e "${RED}Opción inválida${NC}"
            sleep 1
            ;;
    esac
}

# Actualizar
update_mks_webos() {
    echo -e "${YELLOW}Actualizando MKS Ultimate WebOS...${NC}"
    cd "$HOME/.local/share/mks-ultimate-webos"
    git pull origin main
    npm ci
    npm run build
    cargo tauri build --target x86_64-unknown-linux-gnu
    echo -e "${GREEN}Actualización completada. Reinicia la aplicación.${NC}"
    read -p "Presiona Enter para continuar..."
}

# Desinstalar
uninstall_mks_webos() {
    echo -e "${RED}⚠️  ADVERTENCIA: Esto eliminará completamente MKS Ultimate WebOS${NC}"
    read -p "¿Estás seguro? Escribe 'SI' para confirmar: " confirm
    if [ "$confirm" != "SI" ]; then
        echo "Cancelado."
        return
    fi
    
    echo -e "${YELLOW}Desinstalando...${NC}"
    
    # Eliminar binarios
    rm -f "$HOME/.local/bin/mks-ultimate-webos"*
    rm -f "$HOME/.local/bin/mks-webos-installer"
    
    # Eliminar .desktop
    rm -f "$HOME/.local/share/applications/mks-ultimate-webos.desktop"
    
    # Eliminar iconos
    rm -f "$HOME/.local/share/icons/hicolor/256x256/apps/mks-ultimate-webos.png"
    
    # Eliminar datos de usuario (opcional)
    read -p "¿Eliminar también configuración y datos de usuario? (s/N): " remove_data
    if [ "$remove_data" = "s" ] || [ "$remove_data" = "S" ]; then
        rm -rf "$HOME/.config/mks-ultimate-webos"
        rm -rf "$HOME/.local/share/mks-ultimate-webos"
    fi
    
    # Actualizar bases de datos
    update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
    gtk-update-icon-cache -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
    
    echo -e "${GREEN}Desinstalación completada.${NC}"
    read -p "Presiona Enter para salir..."
    exit 0
}

# Bucle principal
while true; do
    show_menu
    read -p "Selecciona una opción [0-9]: " choice
    run_option "$choice"
done
EOF
    
    chmod +x "$BIN_DIR/mks-webos-installer"
    log_success "Lanzador GUI creado en $BIN_DIR/mks-webos-installer"
}

# Verificar instalación
verify_installation() {
    log_step "Verificando instalación..."
    
    # Verificar ejecutable
    if [ -x "$BIN_DIR/mks-ultimate-webos.AppImage" ] || command_exists mks-ultimate-webos; then
        log_success "Ejecutable encontrado"
    else
        log_error "Ejecutable no encontrado"
        return 1
    fi
    
    # Verificar .desktop
    if [ -f "$DESKTOP_ENTRY_DIR/mks-ultimate-webos.desktop" ]; then
        log_success "Entrada .desktop creada"
    else
        log_warn "Entrada .desktop no encontrada"
    fi
    
    # Verificar icono
    if [ -f "$ICON_DIR/mks-ultimate-webos.png" ]; then
        log_success "Icono instalado"
    else
        log_warn "Icono no encontrado"
    fi
    
    # Verificar lanzador GUI
    if [ -x "$BIN_DIR/mks-webos-installer" ]; then
        log_success "Lanzador GUI instalado"
    else
        log_warn "Lanzador GUI no encontrado"
    fi
    
    log_success "Verificación completada"
}

# Mostrar resumen final
show_summary() {
    echo ""
    echo -e "${CYAN}╔═══════════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║                    🎉 INSTALACIÓN COMPLETADA 🎉                   ║${NC}"
    echo -e "${CYAN}╚═══════════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${GREEN}MKS Ultimate WebOS se ha instalado correctamente.${NC}"
    echo ""
    echo -e "${BLUE}Ubicaciones:${NC}"
    echo -e "  📁 AppImage:     ${YELLOW}$BIN_DIR/mks-ultimate-webos.AppImage${NC}"
    echo -e "  🚀 Lanzador GUI: ${YELLOW}$BIN_DIR/mks-webos-installer${NC}"
    echo -e "  🖥️  Entrada .desktop: ${YELLOW}$DESKTOP_ENTRY_DIR/mks-ultimate-webos.desktop${NC}"
    echo -e "  🎨 Icono:        ${YELLOW}$ICON_DIR/mks-ultimate-webos.png${NC}"
    echo -e "  📦 Repositorio:  ${YELLOW}$INSTALL_DIR${NC}"
    echo ""
    echo -e "${BLUE}Cómo usar:${NC}"
    echo -e "  ${GREEN}1.${NC} Busca 'MKS Ultimate WebOS' en tu menú de aplicaciones"
    echo -e "  ${GREEN}2.${NC} Ejecuta en terminal: ${YELLOW}mks-webos-installer${NC} (menú GUI interactivo)"
    echo -e "  ${GREEN}3.${NC} Ejecuta directo: ${YELLOW}mks-ultimate-webos${NC} (inicia escritorio completo)"
    echo -e "  ${GREEN}4.${NC} Opciones: ${YELLOW}mks-ultimate-webos --help${NC}"
    echo ""
    echo -e "${MAGENTA}Características disponibles:${NC}"
    echo -e "  🖥️  Escritorio Aero Glass + Fluent + Zorin 18.1"
    echo -e "  🌐 Navegador WebView nativo (pestañas, historial, favoritos)"
    echo -e "  ⌨️  Terminal PTY real (bash/zsh/fish/PowerShell/WSL)"
    echo -e "  🔐 Cliente SSH/SFTP visual + túneles -L/-R"
    echo -e "  🔍 Escáner 150+ herramientas (install 1-clic)"
    echo -e "  📦 Wizard instaladores (AppImage/DEB/RPM)"
    echo ""
    echo -e "${CYAN}¿Quieres lanzar el instalador GUI ahora? (s/N)${NC}"
    read -r launch_now
    if [[ "$launch_now" =~ ^[Ss]$ ]]; then
        exec "$BIN_DIR/mks-webos-installer"
    fi
}

# Función principal
main() {
    show_banner
    
    # Verificar si se ejecuta como root
    if [ "$EUID" -eq 0 ]; then
        log_error "No ejecutes este script como root. Usa tu usuario normal."
        exit 1
    fi
    
    # Verificar arquitectura
    if [ "$(uname -m)" != "x86_64" ]; then
        log_error "Arquitectura no soportada: $(uname -m). Se requiere x86_64."
        exit 1
    fi
    
    log_info "Iniciando auto-instalación de MKS Ultimate WebOS..."
    echo ""
    
    # Pasos de instalación
    detect_distro
    echo ""
    
    if ! check_prerequisites; then
        echo ""
        log_warn "Instalando dependencias faltantes..."
        install_dependencies
        install_rust
        install_nodejs
        install_tauri_cli
        install_appimagetool
        echo ""
    fi
    
    setup_repository
    echo ""
    
    build_project
    echo ""
    
    install_application
    echo ""
    
    create_gui_launcher
    echo ""
    
    verify_installation
    echo ""
    
    show_summary
}

# Manejo de errores
trap 'log_error "Error en línea $LINENO. Código de salida: $?"; exit 1' ERR

# Ejecutar
main "$@"