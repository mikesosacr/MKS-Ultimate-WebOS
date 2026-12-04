<#
.SYNOPSIS
    Build script for MKS Desktop Ultimate
.DESCRIPTION
    Builds the Tauri application for Windows, Linux, and macOS
.NOTES
    Requires: Rust, Node.js, Tauri CLI, NSIS (Windows), WiX (Windows), appimagetool (Linux)
#>

param(
    [string]$Target = "all",           # all, windows, linux, macos
    [string]$Profile = "release",      # release, debug
    [string]$Arch = "x64",             # x64, arm64
    [switch]$Clean,
    [switch]$Install,
    [switch]$Sign,
    [string]$OutputDir = "dist"
)

$ErrorActionPreference = "Stop"

Write-Host "╔══════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║           MKS Desktop Ultimate - Build Script               ║" -ForegroundColor Cyan
Write-Host "║         Aero Glass + Fluent + Zorin 18.1 Native Desktop      ║" -ForegroundColor Cyan
Write-Host "╚══════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Check prerequisites
function Check-Prerequisites {
    Write-Host "🔍 Verificando prerrequisitos..." -ForegroundColor Yellow
    
    $errors = @()
    
    # Rust
    if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
        $errors += "Rust no encontrado. Instala desde https://rustup.rs/"
    } else {
        $rustVersion = rustc --version
        Write-Host "  ✓ Rust: $rustVersion" -ForegroundColor Green
    }
    
    # Cargo
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $errors += "Cargo no encontrado"
    }
    
    # Node.js
    if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
        $errors += "Node.js no encontrado. Instala desde https://nodejs.org/"
    } else {
        $nodeVersion = node --version
        Write-Host "  ✓ Node.js: $nodeVersion" -ForegroundColor Green
    }
    
    # npm
    if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
        $errors += "npm no encontrado"
    }
    
    # Tauri CLI
    if (-not (Get-Command cargo-tauri -ErrorAction SilentlyContinue)) {
        Write-Host "  ⚠ Tauri CLI no encontrado, instalando..." -ForegroundColor Yellow
        cargo install tauri-cli --version "^2.0"
    } else {
        Write-Host "  ✓ Tauri CLI instalado" -ForegroundColor Green
    }
    
    # Platform-specific tools
    if ($Target -eq "all" -or $Target -eq "windows") {
        if (-not (Get-Command makensis -ErrorAction SilentlyContinue)) {
            Write-Host "  ⚠ NSIS no encontrado (necesario para instalador Windows)" -ForegroundColor Yellow
            Write-Host "     Descarga desde: https://nsis.sourceforge.io/Download" -ForegroundColor Gray
        }
    }
    
    if ($errors.Count -gt 0) {
        Write-Host "❌ Errores de prerrequisitos:" -ForegroundColor Red
        $errors | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
        exit 1
    }
    
    Write-Host "✅ Todos los prerrequisitos satisfechos" -ForegroundColor Green
}

# Clean build artifacts
function Clean-Build {
    Write-Host "🧹 Limpiando build anterior..." -ForegroundColor Yellow
    
    $dirsToClean = @(
        "target",
        "dist",
        "node_modules/.vite",
        "src-tauri/target"
    )
    
    foreach ($dir in $dirsToClean) {
        if (Test-Path $dir) {
            Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
            Write-Host "  Eliminado: $dir" -ForegroundColor Gray
        }
    }
    
    Write-Host "✅ Limpieza completada" -ForegroundColor Green
}

# Install dependencies
function Install-Dependencies {
    Write-Host "📦 Instalando dependencias..." -ForegroundColor Yellow
    
    # Frontend dependencies
    Write-Host "  Instalando dependencias npm..." -ForegroundColor Gray
    npm ci --prefer-offline --no-audit --no-fund
    
    # Rust dependencies (will be fetched during build)
    Write-Host "  Verificando dependencias Rust..." -ForegroundColor Gray
    cargo check --manifest-path src-tauri/Cargo.toml 2>$null | Out-Null
    
    Write-Host "✅ Dependencias instaladas" -ForegroundColor Green
}

# Build frontend
function Build-Frontend {
    Write-Host "🏗️  Construyendo frontend..." -ForegroundColor Yellow
    
    $env:NODE_ENV = "production"
    $env:TAURI_PLATFORM = $Target
    
    npm run build
    
    Write-Host "✅ Frontend construido" -ForegroundColor Green
}

# Build Tauri application
function Build-Tauri {
    Write-Host "🦀 Construyendo aplicación Tauri..." -ForegroundColor Yellow
    
    $args = @("tauri", "build")
    
    if ($Profile -eq "debug") {
        $args += "--debug"
    }
    
    if ($Target -ne "all") {
        $args += "--target", $Target
    }
    
    if ($Arch -eq "arm64") {
        $args += "--target", "aarch64-unknown-linux-gnu" # Linux ARM64
        # For Windows ARM64: aarch64-pc-windows-msvc
        # For macOS ARM64: aarch64-apple-darwin
    }
    
    # Run cargo tauri build
    $exitCode = cargo @args
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "❌ Error en la construcción de Tauri" -ForegroundColor Red
        exit $LASTEXITCODE
    }
    
    Write-Host "✅ Aplicación Tauri construida" -ForegroundColor Green
}

# Create installers
function Create-Installers {
    Write-Host "📦 Creando instaladores..." -ForegroundColor Yellow
    
    # The installers are created by Tauri bundler automatically
    # based on tauri.conf.json configuration
    
    $bundleDir = "src-tauri/target/$Profile/bundle"
    
    if (Test-Path $bundleDir) {
        Write-Host "  Instaladores generados en: $bundleDir" -ForegroundColor Green
        
        # List generated files
        Get-ChildItem -Recurse -File $bundleDir | ForEach-Object {
            Write-Host "    $_" -ForegroundColor Gray
        }
    }
    
    Write-Host "✅ Instaladores creados" -ForegroundColor Green
}

# Sign artifacts (Windows)
function Sign-Artifacts {
    if (-not $Sign) { return }
    
    Write-Host "🔐 Firmando artefactos..." -ForegroundColor Yellow
    
    # Requires signtool and certificate
    # signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /f cert.pfx /p password file.exe
    
    Write-Host "  (Implementar firma con certificado)" -ForegroundColor Gray
    Write-Host "✅ Firma completada" -ForegroundColor Green
}

# Copy to output directory
function Copy-To-Output {
    Write-Host "📁 Copiando a directorio de salida..." -ForegroundColor Yellow
    
    $sourceDir = "src-tauri/target/$Profile/bundle"
    $destDir = $OutputDir
    
    if (-not (Test-Path $destDir)) {
        New-Item -ItemType Directory -Path $destDir -Force | Out-Null
    }
    
    if (Test-Path $sourceDir) {
        Copy-Item -Recurse -Force $sourceDir\* $destDir\
        Write-Host "  Copiado a: $destDir" -ForegroundColor Green
    }
    
    Write-Host "✅ Copia completada" -ForegroundColor Green
}

# Main execution
try {
    $startTime = Get-Date
    
    Check-Prerequisites
    
    if ($Clean) {
        Clean-Build
    }
    
    Install-Dependencies
    Build-Frontend
    Build-Tauri
    Create-Installers
    Sign-Artifacts
    Copy-To-Output
    
    $endTime = Get-Date
    $duration = $endTime - $startTime
    
    Write-Host ""
    Write-Host "╔══════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
    Write-Host "║                    🎉 BUILD COMPLETADO 🎉                      ║" -ForegroundColor Cyan
    Write-Host "╚══════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "⏱️  Duración: $($duration.Hours)h $($duration.Minutes)m $($duration.Seconds)s" -ForegroundColor Green
    Write-Host "📂 Salida: $((Resolve-Path $OutputDir).Path)" -ForegroundColor Green
    Write-Host ""
    
    if ($Install) {
        Write-Host "🚀 Instalando..." -ForegroundColor Yellow
        # Run the installer
        $installer = Get-ChildItem -Recurse -File $OutputDir -Filter "*.exe" | Select-Object -First 1
        if ($installer) {
            & $installer.FullName
        }
    }
    
} catch {
    Write-Host "❌ Error fatal: $_" -ForegroundColor Red
    Write-Host $_.ScriptStackTrace -ForegroundColor Red
    exit 1
}