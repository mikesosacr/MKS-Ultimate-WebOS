<#
.SYNOPSIS
    MKS Ultimate WebOS - GitHub Repository Setup Script (PowerShell)
    Creates the GitHub repository and pushes initial code

.DESCRIPTION
    This script automates the creation of the MKS-Ultimate-WebOS repository on GitHub,
    configures branch protection, labels, and creates an initial alpha release.

.NOTES
    Requires: GitHub CLI (gh) installed and authenticated
    Run from the project root directory
#>

param(
    [string]$RepoName = "MKS-Ultimate-WebOS",
    [string]$Description = "Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment",
    [string]$Visibility = "public",  # public or private
    [string]$DefaultBranch = "main"
)

$ErrorActionPreference = "Stop"

# Colors
$Red = "$([char]27)[0;31m"
$Green = "$([char]27)[0;32m"
$Yellow = "$([char]27)[1;33m"
$Blue = "$([char]27)[0;34m"
$Cyan = "$([char]27)[0;36m"
$NC = "$([char]27)[0m"

function Write-Log {
    param([string]$Message, [string]$Level = "INFO")
    $colors = @{
        INFO = $Blue
        SUCCESS = $Green
        WARN = $Yellow
        ERROR = $Red
    }
    $color = $colors[$Level]
    Write-Host "$($colors[$Level])[$Level]$NC $Message"
}

# Check GitHub CLI
function Check-GhCli {
    Write-Log "Verificando GitHub CLI..." "INFO"
    
    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
        Write-Log "GitHub CLI (gh) no está instalado." "ERROR"
        Write-Host "Instálalo desde: https://cli.github.com/"
        Write-Host "Windows: winget install GitHub.cli"
        Write-Host "Chocolatey: choco install gh"
        Write-Host "Scoop: scoop install gh"
        exit 1
    }
    
    if (-not (gh auth status 2>$null)) {
        Write-Log "No estás autenticado en GitHub CLI." "WARN"
        Write-Host "Ejecuta: gh auth login"
        exit 1
    }
    
    Write-Log "GitHub CLI configurado y autenticado" "SUCCESS"
}

# Create GitHub repo
function New-GitHubRepo {
    Write-Log "Creando repositorio en GitHub: $RepoName" "STEP"
    
    if (gh repo view "$RepoName" --json name --jq .name 2>$null) {
        Write-Log "El repositorio $RepoName ya existe." "WARN"
        $useExisting = Read-Host "¿Quieres usar el existente? (s/N)"
        if ($useExisting -notmatch '^[Ss]$') {
            Write-Log "Operación cancelada." "ERROR"
            exit 1
        }
    } else {
        gh repo create "$RepoName" `
            --description "$Description" `
            --$Visibility `
            --default-branch "$DefaultBranch" `
            --enable-issues `
            --enable-wiki `
            --enable-discussions `
            --add-readme:$false `
            --clone:$false
        
        Write-Log "Repositorio creado: https://github.com/$(gh api user --jq .login)/$RepoName" "SUCCESS"
    }
}

# Setup local repo
function Setup-LocalRepo {
    Write-Log "Configurando repositorio local..." "STEP"
    
    $projectDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
    Set-Location $projectDir
    
    if (-not (Test-Path ".git")) {
        git init
        git branch -M $DefaultBranch
    }
    
    $githubUser = gh api user --jq .login
    $remoteUrl = "https://github.com/$githubUser/$RepoName.git"
    
    if (git remote get-url origin 2>$null) {
        git remote set-url origin $remoteUrl
    } else {
        git remote add origin $remoteUrl
    }
    
    Write-Log "Remote configurado: $remoteUrl" "SUCCESS"
}

# Create .gitignore
function New-GitIgnore {
    Write-Log "Verificando .gitignore..." "STEP"
    
    if (-not (Test-Path ".gitignore")) {
        @"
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
"@ | Set-Content -Path ".gitignore" -Encoding UTF8
        
        Write-Log ".gitignore creado" "SUCCESS"
    } else {
        Write-Log ".gitignore ya existe" "INFO"
    }
}

# Initial commit
function New-InitialCommit {
    Write-Log "Creando commit inicial..." "STEP"
    
    git add -A
    
    if (-not (git diff --cached --quiet)) {
        $message = @"
feat: initial commit - MKS Ultimate WebOS

- Aero Glass + Fluent + Zorin 18.1 native desktop environment
- Real WebView browser with tabs, history, bookmarks
- Real PTY terminal (bash/zsh/fish/PowerShell/WSL)
- SSH/SFTP client with tunnels (-L/-R), agent/X11 forwarding
- System tool scanner (150+ tools, 1-click install)
- Native installer builder (AppImage/DEB/RPM/NSIS/MSI/DMG/PKG)
- Real file system API (native Rust, network mounts)
- System monitor (CPU/RAM/Disk/Network/Temp)
- Cross-platform: Linux, Windows, macOS
- Built with Tauri 2.0 (Rust + WebView)
"@
        
        git commit -m $message
        Write-Log "Commit inicial creado" "SUCCESS"
    } else {
        Write-Log "No hay cambios para commitear" "INFO"
    }
}

# Push to GitHub
function Push-ToGitHub {
    Write-Log "Subiendo a GitHub..." "STEP"
    
    git push -u origin $DefaultBranch
    
    $githubUser = gh api user --jq .login
    Write-Log "Código subido a GitHub" "SUCCESS"
    Write-Host ""
    Write-Host "${Green}Repositorio listo en: ${Cyan}https://github.com/$githubUser/$RepoName${NC}"
}

# Configure repo settings
function Set-RepoSettings {
    Write-Log "Configurando ajustes del repositorio..." "STEP"
    
    $githubUser = gh api user --jq .login
    
    # Enable GitHub Actions
    try {
        gh api -X PUT "repos/$githubUser/$RepoName/actions/permissions" `
            -f enabled=$true `
            -f allowed_actions="all"
        Write-Log "GitHub Actions habilitado" "SUCCESS"
    } catch {
        Write-Log "No se pudo habilitar GitHub Actions" "WARN"
    }
    
    # Branch protection
    try {
        $protection = @{
            required_status_checks = @{
                strict = $true
                contexts = @("lint", "rust-check", "frontend-build")
            }
            enforce_admins = $false
            required_pull_request_reviews = @{
                required_approving_review_count = 1
                dismiss_stale_reviews = $true
            }
            restrictions = $null
            allow_force_pushes = $false
            allow_deletions = $false
        } | ConvertTo-Json -Depth 5
        
        gh api -X PUT "repos/$githubUser/$RepoName/branches/$DefaultBranch/protection" `
            --input $protection
        Write-Log "Branch protection configurado" "SUCCESS"
    } catch {
        Write-Log "No se pudo configurar branch protection (requiere repo público o plan Pro)" "WARN"
    }
    
    # Create labels
    $labels = @(
        @{name="bug"; color="d73a4a"; description="Algo no funciona"}
        @{name="enhancement"; color="a2eeef"; description="Nueva funcionalidad"}
        @{name="documentation"; color="0075ca"; description="Mejoras en documentación"}
        @{name="good first issue"; color="7057ff"; description="Bueno para principiantes"}
        @{name="help wanted"; color="008672"; description="Se necesita ayuda"}
        @{name="priority: high"; color="b60205"; description="Prioridad alta"}
        @{name="priority: low"; color="0e8a16"; description="Prioridad baja"}
        @{name="wontfix"; color="ffffff"; description="No se corregirá"}
        @{name="platform: linux"; color="1d76db"; description="Específico Linux"}
        @{name="platform: windows"; color="0078d7"; description="Específico Windows"}
        @{name="platform: macos"; color="999999"; description="Específico macOS"}
        @{name="area: frontend"; color="fbca04"; description="Frontend React/TS"}
        @{name="area: backend"; color="5319e7"; description="Backend Rust"}
        @{name="area: installer"; color="e99695"; description="Instaladores"}
        @{name="area: terminal"; color="6f42c1"; description="Terminal PTY"}
        @{name="area: ssh"; color="20b2aa"; description="Cliente SSH"}
        @{name="area: browser"; color="17a2b8"; description="Navegador WebView"}
    )
    
    foreach ($label in $labels) {
        try {
            gh api -X POST "repos/$githubUser/$RepoName/labels" `
                -f name=$label.name `
                -f color=$label.color `
                -f description=$label.description
        } catch { }
    }
    
    Write-Log "Labels creados" "SUCCESS"
}

# Create initial release
function New-InitialRelease {
    Write-Log "Creando release inicial..." "STEP"
    
    $version = "v1.0.0-alpha"
    $githubUser = gh api user --jq .login
    
    $notes = @"
## 🎉 Primer release alpha de MKS Ultimate WebOS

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
curl -fsSL https://raw.githubusercontent.com/$githubUser/$RepoName/main/install-linux-auto.sh | bash
\`\`\`

### 📋 Prerrequisitos
- Rust 1.75+
- Node.js 20+
- Tauri CLI 2.0
- WebKitGTK 4.1, libayatana-appindicator3, librsvg2
"@
    
    gh release create $version `
        --title "MKS Ultimate WebOS $version" `
        --notes $notes `
        --prerelease
    
    Write-Log "Release inicial creado: $version" "SUCCESS"
}

# Main
function Main {
    Write-Host "${Cyan}"
    Write-Host "    ╔═══════════════════════════════════════════════════════════════════╗"
    Write-Host "    ║                                                               ║"
    Write-Host "    ║     ███╗   ███╗ █████╗ ██████╗ ███████╗███████╗███████╗       ║"
    Write-Host "    ║     ████╗ ████║██╔══██╗██╔══██╗██╔════╝██╔════╝██╔════╝       ║"
    Write-Host "    ║     ██╔████╔██║███████║██████╔╝█████╗  ███████╗█████╗         ║"
    Write-Host "    ║     ██║╚██╔╝██║██╔══██║██╔══██╗██╔══╝  ╚════██║██╔══╝         ║"
    Write-Host "    ║     ██║ ╚═╝ ██║██║  ██║██║  ██║███████╗███████║███████╗       ║"
    Write-Host "    ║     ╚═╝     ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝       ║"
    Write-Host "    ║                                                               ║"
    Write-Host "    ║          GitHub Repository Setup - MKS Ultimate WebOS         ║"
    Write-Host "    ╚══════════════════════════════════════════════════════════════════╝"
    Write-Host "${NC}"
    
    Check-GhCli
    New-GitHubRepo
    Setup-LocalRepo
    New-GitIgnore
    New-InitialCommit
    Push-ToGitHub
    Set-RepoSettings
    New-InitialRelease
    
    $githubUser = gh api user --jq .login
    
    Write-Host ""
    Write-Host "${Green}╔═══════════════════════════════════════════════════════════════════╗${NC}"
    Write-Host "${Green}║                    🎉 REPOSITORIO CREADO 🎉                       ║${NC}"
    Write-Host "${Green}╚═══════════════════════════════════════════════════════════════════╝${NC}"
    Write-Host ""
    Write-Host "${Cyan}URL del repositorio:${NC} https://github.com/$githubUser/$RepoName"
    Write-Host "${Cyan}Auto-instalador Linux:${NC} https://raw.githubusercontent.com/$githubUser/$RepoName/main/install-linux-auto.sh"
    Write-Host ""
    Write-Host "${Blue}Próximos pasos:${NC}"
    Write-Host "  1. Configura secrets en GitHub para firmado de código (opcional)"
    Write-Host "  2. Revisa .github/workflows/ci.yml para CI/CD"
    Write-Host "  3. Ejecuta el auto-instalador en una VM Linux para probar"
    Write-Host "  4. Crea issues para roadmap v1.1+"
}

# Run
Main