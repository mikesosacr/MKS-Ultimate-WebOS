#!/bin/bash
# ==============================================================================
# MKS Ultimate WebOS - GitHub Repository Setup Script
# Crea el repositorio en GitHub y sube el código inicial
# ==============================================================================

set -euo pipefail

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

# Configuración
REPO_NAME="MKS-Ultimate-WebOS"
REPO_DESCRIPTION="Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment - MKS Ultimate WebOS"
REPO_VISIBILITY="public"  # public o private
DEFAULT_BRANCH="main"

# Funciones de logging
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[✓]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[⚠]${NC} $1"; }
log_error() { echo -e "${RED}[✗]${NC} $1"; }
log_step() { echo -e "${CYAN}[PASO]${NC} $1"; }

# Verificar gh CLI
check_gh_cli() {
    if ! command -v gh &> /dev/null; then
        log_error "GitHub CLI (gh) no está instalado."
        echo "Instálalo desde: https://cli.github.com/"
        echo ""
        echo "Ubuntu/Debian: sudo apt install gh"
        echo "Fedora: sudo dnf install gh"
        echo "Arch: sudo pacman -S github-cli"
        echo "macOS: brew install gh"
        echo "Windows: winget install GitHub.cli"
        exit 1
    fi
    
    # Verificar autenticación
    if ! gh auth status &> /dev/null; then
        log_warn "No estás autenticado en GitHub CLI."
        echo "Ejecuta: gh auth login"
        exit 1
    fi
    
    log_success "GitHub CLI configurado y autenticado"
}

# Crear repositorio en GitHub
create_github_repo() {
    log_step "Creando repositorio en GitHub: $REPO_NAME"
    
    if gh repo view "$REPO_NAME" --json name --jq .name &> /dev/null; then
        log_warn "El repositorio $REPO_NAME ya existe."
        read -p "¿Quieres usar el existente? (s/N): " use_existing
        if [[ ! "$use_existing" =~ ^[Ss]$ ]]; then
            log_error "Operación cancelada."
            exit 1
        fi
    else
        gh repo create "$REPO_NAME" \
            --description "$REPO_DESCRIPTION" \
            --$REPO_VISIBILITY \
            --default-branch "$DEFAULT_BRANCH" \
            --enable-issues \
            --enable-wiki \
            --enable-discussions \
            --add-readme=false \
            --clone=false
        
        log_success "Repositorio creado: https://github.com/$(gh api user --jq .login)/$REPO_NAME"
    fi
}

# Configurar repositorio local
setup_local_repo() {
    log_step "Configurando repositorio local..."
    
    PROJECT_DIR="$(dirname "$0")"
    cd "$PROJECT_DIR"
    
    # Inicializar git si no existe
    if [ ! -d .git ]; then
        git init
        git branch -M "$DEFAULT_BRANCH"
    fi
    
    # Configurar remote
    local github_user=$(gh api user --jq .login)
    local remote_url="https://github.com/$github_user/$REPO_NAME.git"
    
    if git remote get-url origin &> /dev/null; then
        git remote set-url origin "$remote_url"
    else
        git remote add origin "$remote_url"
    fi
    
    log_success "Remote configurado: $remote_url"
}

# Crear .gitignore si no existe
create_gitignore() {
    log_step "Verificando .gitignore..."
    
    if [ ! -f .gitignore ]; then
        cat > .gitignore << 'EOF'
# Dependencies
node_modules/
target/
dist/
build/

# Rust
Cargo.lock
*.rs.bk

# IDE
.vscode/
.idea/
*.swp
*.swo
*~

# OS
.DS_Store
Thumbs.db

# Logs
*.log
npm-debug.log*
yarn-debug.log*
yarn-error.log*

# Environment
.env
.env.local
.env.*.local

# Tauri
src-tauri/target/
src-tauri/*.app
src-tauri/*.dmg
src-tauri/*.appimage
src-tauri/*.deb
src-tauri/*.rpm
src-tauri/*.msi
src-tauri/*.exe

# Test
coverage/
.nyc_output/

# Misc
*.pem
.vercel
.netlify
EOF
        log_success ".gitignore creado"
    else
        log_info ".gitignore ya existe"
    fi
}

# Commit inicial
initial_commit() {
    log_step "Creando commit inicial..."
    
    git add -A
    
    # Verificar si hay cambios
    if git diff --cached --quiet; then
        log_info "No hay cambios para commitear"
        return
    fi
    
    git commit -m "feat: initial commit - MKS Ultimate WebOS

- Aero Glass + Fluent + Zorin 18.1 native desktop environment
- Real WebView browser with tabs, history, bookmarks
- Real PTY terminal (bash/zsh/fish/PowerShell/WSL)
- SSH/SFTP client with tunnels (-L/-R), agent/X11 forwarding
- System tool scanner (150+ tools, 1-click install)
- Native installer builder (AppImage/DEB/RPM/NSIS/MSI/DMG/PKG)
- Real file system API (native Rust, network mounts)
- System monitor (CPU/RAM/Disk/Network/Temp)
- Cross-platform: Linux, Windows, macOS
- Built with Tauri 2.0 (Rust + WebView)"
    
    log_success "Commit inicial creado"
}

# Push a GitHub
push_to_github() {
    log_step "Subiendo a GitHub..."
    
    git push -u origin "$DEFAULT_BRANCH"
    
    log_success "Código subido a GitHub"
    
    local github_user=$(gh api user --jq .login)
    echo ""
    echo -e "${GREEN}Repositorio listo en: ${CYAN}https://github.com/$github_user/$REPO_NAME${NC}"
}

# Configurar branch protection y settings
configure_repo_settings() {
    log_step "Configurando ajustes del repositorio..."
    
    local github_user=$(gh api user --jq .login)
    
    # Habilitar GitHub Actions
    gh api -X PUT "repos/$github_user/$REPO_NAME/actions/permissions" \
        -f enabled=true \
        -f allowed_actions=all
    
    # Configurar branch protection para main
    gh api -X PUT "repos/$github_user/$REPO_NAME/branches/$DEFAULT_BRANCH/protection" \
        -f required_status_checks='{"strict":true,"contexts":["lint","rust-check","frontend-build"]}' \
        -f enforce_admins=false \
        -f required_pull_request_reviews='{"required_approving_review_count":1,"dismiss_stale_reviews":true}' \
        -f restrictions=null \
        -f allow_force_pushes=false \
        -f allow_deletions=false \
        2>/dev/null || log_warn "No se pudo configurar branch protection (requiere repo público o plan Pro)"
    
    # Crear labels por defecto
    local labels=(
        "bug|d73a4a|Algo no funciona"
        "enhancement|a2eeef|Nueva funcionalidad"
        "documentation|0075ca|Mejoras en documentación"
        "good first issue|7057ff|Bueno para principiantes"
        "help wanted|008672|Se necesita ayuda"
        "priority: high|b60205|Prioridad alta"
        "priority: low|0e8a16|Prioridad baja"
        "wontfix|ffffff|No se corregirá"
        "platform: linux|1d76db|Específico Linux"
        "platform: windows|0078d7|Específico Windows"
        "platform: macos|999999|Específico macOS"
        "area: frontend|fbca04|Frontend React/TS"
        "area: backend|5319e7|Backend Rust"
        "area: installer|e99695|Instaladores"
        "area: terminal|6f42c1|Terminal PTY"
        "area: ssh|20b2aa|Cliente SSH"
        "area: browser|17a2b8|Navegador WebView"
    )
    
    for label in "${labels[@]}"; do
        IFS='|' read -r name color description <<< "$label"
        gh api -X POST "repos/$github_user/$REPO_NAME/labels" \
            -f name="$name" \
            -f color="$color" \
            -f description="$description" \
            2>/dev/null || true
    done
    
    log_success "Configuración del repositorio completada"
}

# Crear release inicial
create_initial_release() {
    log_step "Creando release inicial..."
    
    local version="v1.0.0-alpha"
    local github_user=$(gh api user --jq .login)
    
    gh release create "$version" \
        --title "MKS Ultimate WebOS $version" \
        --notes "## 🎉 Primer release alpha de MKS Ultimate WebOS

### ✨ Características principales
- **Escritorio nativo**: Aero Glass + Fluent + Zorin 18.1
- **Navegador WebView**: Pestañas reales, historial, favoritos
- **Terminal PTY**: bash/zsh/fish/PowerShell/WSL real
- **Cliente SSH/SFTP**: Túneles, agent forwarding, UI visual
- **Escáner herramientas**: 150+ tools, install 1-clic por distro
- **Instalador nativo**: AppImage, DEB, RPM, NSIS, MSI, DMG, PKG
- **Sistema de archivos real**: API nativa Rust + montaje red
- **Monitor sistema**: CPU/RAM/Disco/Red/Temp + alertas

### 📦 Descargas
Los instaladores se generarán automáticamente via GitHub Actions en futuras releases.

### 🚀 Instalación rápida (Linux)
\`\`\`bash
curl -fsSL https://raw.githubusercontent.com/$github_user/$REPO_NAME/main/install-linux-auto.sh | bash
\`\`\`

### 📋 Prerrequisitos
- Rust 1.75+
- Node.js 20+
- Tauri CLI 2.0
- WebKitGTK 4.1, libayatana-appindicator3, librsvg2" \
        --prerelease
    
    log_success "Release inicial creado: $version"
}

# Función principal
main() {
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
    ║          GitHub Repository Setup - MKS Ultimate WebOS         ║
    ╚══════════════════════════════════════════════════════════════════╝
EOF
    echo -e "${NC}"
    
    check_gh_cli
    create_github_repo
    setup_local_repo
    create_gitignore
    initial_commit
    push_to_github
    configure_repo_settings
    create_initial_release
    
    echo ""
    echo -e "${GREEN}╔═══════════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${GREEN}║                    🎉 REPOSITORIO CREADO 🎉                       ║${NC}"
    echo -e "${GREEN}╚═══════════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    
    local github_user=$(gh api user --jq .login)
    echo -e "${CYAN}URL del repositorio:${NC} https://github.com/$github_user/$REPO_NAME"
    echo -e "${CYAN}Auto-instalador Linux:${NC} https://raw.githubusercontent.com/$github_user/$REPO_NAME/main/install-linux-auto.sh"
    echo ""
    echo -e "${BLUE}Próximos pasos:${NC}"
    echo "  1. Configura secrets en GitHub para firmado de código (opcional)"
    echo "  2. Revisa .github/workflows/ci.yml para CI/CD"
    echo "  3. Ejecuta el auto-instalador en una VM Linux para probar"
    echo "  4. Crea issues para roadmap v1.1+"
}

# Ejecutar
main "$@"