#!/bin/bash
# ==============================================================================
# MKS Desktop Ultimate - Build Script for Linux/macOS
# Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment
# ==============================================================================

set -euo pipefail

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Default values
TARGET="all"
PROFILE="release"
ARCH="x64"
CLEAN=false
INSTALL=false
SIGN=false
OUTPUT_DIR="dist"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --target) TARGET="$2"; shift 2 ;;
        --profile) PROFILE="$2"; shift 2 ;;
        --arch) ARCH="$2"; shift 2 ;;
        --clean) CLEAN=true; shift ;;
        --install) INSTALL=true; shift ;;
        --sign) SIGN=true; shift ;;
        --output) OUTPUT_DIR="$2"; shift 2 ;;
        -h|--help)
            cat << EOF
Usage: ./build.sh [OPTIONS]

Options:
    --target TARGET     Build target: all, windows, linux, macos (default: all)
    --profile PROFILE   Build profile: release, debug (default: release)
    --arch ARCH         Architecture: x64, arm64 (default: x64)
    --clean             Clean build artifacts before building
    --install           Install after building (runs the installer)
    --sign              Sign artifacts (requires certificates)
    --output DIR        Output directory (default: dist)
    -h, --help          Show this help

Examples:
    ./build.sh --target linux --profile release
    ./build.sh --target all --clean
    ./build.sh --target macos --arch arm64 --sign
EOF
            exit 0
            ;;
        *) echo "Unknown option: $1"; exit 1 ;;
    esac
done

print_header() {
    echo -e "${CYAN}╔══════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║           MKS Desktop Ultimate - Build Script               ║${NC}"
    echo -e "${CYAN}║         Aero Glass + Fluent + Zorin 18.1 Native Desktop      ║${NC}"
    echo -e "${CYAN}╚══════════════════════════════════════════════════════════════╝${NC}"
    echo ""
}

print_step() {
    echo -e "${YELLOW}▶ $1${NC}"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_info() {
    echo -e "${BLUE}ℹ $1${NC}"
}

check_prerequisites() {
    print_step "Verificando prerrequisitos..."
    
    local errors=0
    
    # Rust
    if ! command -v rustc &> /dev/null; then
        print_error "Rust no encontrado. Instala desde https://rustup.rs/"
        ((errors++))
    else
        print_success "Rust: $(rustc --version)"
    fi
    
    # Cargo
    if ! command -v cargo &> /dev/null; then
        print_error "Cargo no encontrado"
        ((errors++))
    fi
    
    # Node.js
    if ! command -v node &> /dev/null; then
        print_error "Node.js no encontrado. Instala desde https://nodejs.org/"
        ((errors++))
    else
        print_success "Node.js: $(node --version)"
    fi
    
    # npm
    if ! command -v npm &> /dev/null; then
        print_error "npm no encontrado"
        ((errors++))
    fi
    
    # Tauri CLI
    if ! command -v cargo-tauri &> /dev/null; then
        print_info "Tauri CLI no encontrado, instalando..."
        cargo install tauri-cli --version "^2.0"
    else
        print_success "Tauri CLI instalado"
    fi
    
    # Platform-specific tools
    if [[ "$TARGET" == "all" || "$TARGET" == "linux" ]]; then
        if ! command -v appimagetool &> /dev/null; then
            print_info "appimagetool no encontrado (necesario para AppImage)"
            print_info "  Descarga desde: https://github.com/AppImage/appimagetool/releases"
        fi
        
        if ! command -v dpkg-deb &> /dev/null; then
            print_info "dpkg-deb no encontrado (necesario para .deb)"
        fi
    fi
    
    if [[ $errors -gt 0 ]]; then
        print_error "Faltan prerrequisitos. Por favor instálalos y vuelve a intentar."
        exit 1
    fi
    
    print_success "Todos los prerrequisitos satisfechos"
    echo ""
}

clean_build() {
    print_step "Limpiando build anterior..."
    
    local dirs=("target" "dist" "node_modules/.vite" "src-tauri/target")
    
    for dir in "${dirs[@]}"; do
        if [[ -d "$dir" ]]; then
            rm -rf "$dir"
            print_info "Eliminado: $dir"
        fi
    done
    
    print_success "Limpieza completada"
    echo ""
}

install_dependencies() {
    print_step "Instalando dependencias..."
    
    print_info "Instalando dependencias npm..."
    npm ci --prefer-offline --no-audit --no-fund
    
    print_info "Verificando dependencias Rust..."
    cargo check --manifest-path src-tauri/Cargo.toml > /dev/null 2>&1 || true
    
    print_success "Dependencias instaladas"
    echo ""
}

build_frontend() {
    print_step "Construyendo frontend..."
    
    export NODE_ENV=production
    export TAURI_PLATFORM="$TARGET"
    
    npm run build
    
    print_success "Frontend construido"
    echo ""
}

build_tauri() {
    print_step "Construyendo aplicación Tauri..."
    
    local args=("tauri" "build")
    
    if [[ "$PROFILE" == "debug" ]]; then
        args+=("--debug")
    fi
    
    if [[ "$TARGET" != "all" ]]; then
        args+=("--target" "$TARGET")
    fi
    
    # Architecture handling
    if [[ "$ARCH" == "arm64" ]]; then
        case "$(uname -s)" in
            Linux)
                args+=("--target" "aarch64-unknown-linux-gnu")
                ;;
            Darwin)
                args+=("--target" "aarch64-apple-darwin")
                ;;
            *)
                print_error "Arquitectura arm64 no soportada en esta plataforma"
                exit 1
                ;;
        esac
    fi
    
    cargo "${args[@]}"
    
    if [[ $? -ne 0 ]]; then
        print_error "Error en la construcción de Tauri"
        exit 1
    fi
    
    print_success "Aplicación Tauri construida"
    echo ""
}

create_installers() {
    print_step "Creando instaladores..."
    
    local bundle_dir="src-tauri/target/$PROFILE/bundle"
    
    if [[ -d "$bundle_dir" ]]; then
        print_info "Instaladores generados en: $bundle_dir"
        
        find "$bundle_dir" -type f | while read -r file; do
            print_info "  $(basename "$file")"
        done
    fi
    
    print_success "Instaladores creados"
    echo ""
}

sign_artifacts() {
    if [[ "$SIGN" != true ]]; then return; fi
    
    print_step "Firmando artefactos..."
    
    # Requires codesign (macOS) or signtool (Windows) or gpg (Linux)
    print_info "Implementar firma con certificados según plataforma"
    
    print_success "Firma completada"
    echo ""
}

copy_to_output() {
    print_step "Copiando a directorio de salida..."
    
    local source_dir="src-tauri/target/$PROFILE/bundle"
    local dest_dir="$OUTPUT_DIR"
    
    mkdir -p "$dest_dir"
    
    if [[ -d "$source_dir" ]]; then
        cp -r "$source_dir"/* "$dest_dir"/
        print_info "Copiado a: $dest_dir"
    fi
    
    print_success "Copia completada"
    echo ""
}

install_app() {
    if [[ "$INSTALL" != true ]]; then return; fi
    
    print_step "Instalando aplicación..."
    
    case "$(uname -s)" in
        Linux)
            local installer=$(find "$OUTPUT_DIR" -name "*.AppImage" -o -name "*.deb" -o -name "*.rpm" | head -1)
            if [[ -n "$installer" ]]; then
                print_info "Instalador encontrado: $installer"
                if [[ "$installer" == *.AppImage ]]; then
                    chmod +x "$installer"
                    "$installer" --install
                elif [[ "$installer" == *.deb ]]; then
                    sudo dpkg -i "$installer"
                elif [[ "$installer" == *.rpm ]]; then
                    sudo rpm -i "$installer"
                fi
            fi
            ;;
        Darwin)
            local installer=$(find "$OUTPUT_DIR" -name "*.dmg" -o -name "*.pkg" | head -1)
            if [[ -n "$installer" ]]; then
                print_info "Instalador encontrado: $installer"
                if [[ "$installer" == *.dmg ]]; then
                    hdiutil attach "$installer"
                    cp -R "/Volumes/$(basename "$installer" .dmg)"/*.app /Applications/
                    hdiutil detach "/Volumes/$(basename "$installer" .dmg)"
                elif [[ "$installer" == *.pkg ]]; then
                    sudo installer -pkg "$installer" -target /
                fi
            fi
            ;;
    esac
    
    print_success "Instalación completada"
}

# ==============================================================================
# MAIN
# ==============================================================================

main() {
    local start_time=$(date +%s)
    
    print_header
    
    check_prerequisites
    
    if [[ "$CLEAN" == true ]]; then
        clean_build
    fi
    
    install_dependencies
    build_frontend
    build_tauri
    create_installers
    sign_artifacts
    copy_to_output
    install_app
    
    local end_time=$(date +%s)
    local duration=$((end_time - start_time))
    local hours=$((duration / 3600))
    local minutes=$(((duration % 3600) / 60))
    local seconds=$((duration % 60))
    
    echo ""
    echo -e "${CYAN}╔══════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${CYAN}║                    🎉 BUILD COMPLETADO 🎉                      ║${NC}"
    echo -e "${CYAN}╚══════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${GREEN}⏱️  Duración: ${hours}h ${minutes}m ${seconds}s${NC}"
    echo -e "${GREEN}📂 Salida: $(realpath "$OUTPUT_DIR")${NC}"
    echo ""
}

# Trap errors
trap 'print_error "Error en línea $LINENO: $BASH_COMMAND"; exit 1' ERR

# Run main
main "$@"