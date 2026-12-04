//! System Tool Scanner - Detects available tools on the host system

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{self, Mutex as AsyncMutex};
use tokio::process::Command as TokioCommand;
use walkdir::WalkDir;
use which::which;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub display_name: String,
    pub category: ToolCategory,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
    pub description: String,
    pub homepage: Option<String>,
    pub install_command: Option<String>,
    pub detected_at: DateTime<Local>,
    pub is_installed: bool,
    pub is_available: bool, // In PATH
    pub capabilities: Vec<ToolCapability>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ToolCategory {
    Shell,
    Editor,
    VersionControl,
    Container,
    Orchestration,
    Language,
    PackageManager,
    BuildTool,
    Database,
    Cloud,
    Monitoring,
    Network,
    Security,
    Virtualization,
    Desktop,
    Utility,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ToolCapability {
    Cli,
    Gui,
    Api,
    Daemon,
    LanguageServer,
    Debugger,
    Profiler,
    Formatter,
    Linter,
    TestRunner,
    PackageManager,
    BuildSystem,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub tools: Vec<ToolInfo>,
    pub categories: HashMap<ToolCategory, Vec<ToolInfo>>,
    pub summary: ScanSummary,
    pub scanned_at: DateTime<Local>,
    pub scan_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub total_tools: usize,
    pub installed: usize,
    pub available_in_path: usize,
    pub by_category: HashMap<ToolCategory, usize>,
    pub missing_recommended: Vec<String>,
}

pub struct ToolScanner {
    known_tools: Arc<AsyncMutex<HashMap<String, ToolDefinition>>>,
    cache: Arc<AsyncMutex<Option<ScanResult>>>,
}

struct ToolDefinition {
    name: String,
    display_name: String,
    category: ToolCategory,
    description: String,
    homepage: Option<String>,
    version_args: Vec<String>,
    install_commands: HashMap<String, String>, // OS -> command
    capabilities: Vec<ToolCapability>,
    path_hints: Vec<String>,
    required_for: Vec<String>,
}

impl ToolScanner {
    pub fn new() -> Self {
        let mut known_tools = HashMap::new();
        Self::populate_known_tools(&mut known_tools);

        Self {
            known_tools: Arc::new(AsyncMutex::new(known_tools)),
            cache: Arc::new(AsyncMutex::new(None)),
        }
    }

    fn populate_known_tools(map: &mut HashMap<String, ToolDefinition>) {
        let tools = vec![
            // Shells
            ToolDefinition {
                name: "bash".to_string(),
                display_name: "Bash".to_string(),
                category: ToolCategory::Shell,
                description: "GNU Bourne-Again SHell".to_string(),
                homepage: Some("https://www.gnu.org/software/bash/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install bash".to_string());
                    m.insert("arch".to_string(), "pacman -S bash".to_string());
                    m.insert("fedora".to_string(), "dnf install bash".to_string());
                    m.insert("windows".to_string(), "winget install GNU.Bash".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::LanguageServer],
                path_hints: vec!["/bin/bash".to_string(), "/usr/bin/bash".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "zsh".to_string(),
                display_name: "Zsh".to_string(),
                category: ToolCategory::Shell,
                description: "Z Shell - extended bash with improvements".to_string(),
                homepage: Some("https://www.zsh.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install zsh".to_string());
                    m.insert("arch".to_string(), "pacman -S zsh".to_string());
                    m.insert("fedora".to_string(), "dnf install zsh".to_string());
                    m.insert("windows".to_string(), "winget install Zsh.Zsh".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/bin/zsh".to_string(), "/usr/bin/zsh".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "fish".to_string(),
                display_name: "Fish Shell".to_string(),
                category: ToolCategory::Shell,
                description: "Friendly Interactive Shell".to_string(),
                homepage: Some("https://fishshell.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install fish".to_string());
                    m.insert("arch".to_string(), "pacman -S fish".to_string());
                    m.insert("fedora".to_string(), "dnf install fish".to_string());
                    m.insert("windows".to_string(), "winget install Fish.Fish".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/fish".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "powershell".to_string(),
                display_name: "PowerShell 7+".to_string(),
                category: ToolCategory::Shell,
                description: "Cross-platform PowerShell Core".to_string(),
                homepage: Some("https://github.com/PowerShell/PowerShell".to_string()),
                version_args: vec!["-Version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install powershell --classic".to_string());
                    m.insert("arch".to_string(), "pacman -S powershell".to_string());
                    m.insert("fedora".to_string(), "dnf install powershell".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install Microsoft.PowerShell".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec![
                    "/usr/bin/pwsh".to_string(),
                    "C:\\Program Files\\PowerShell\\7\\pwsh.exe".to_string(),
                ],
                required_for: vec![],
            },
            // Editors
            ToolDefinition {
                name: "code".to_string(),
                display_name: "Visual Studio Code".to_string(),
                category: ToolCategory::Editor,
                description: "Code editor by Microsoft".to_string(),
                homepage: Some("https://code.visualstudio.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install code --classic".to_string());
                    m.insert("arch".to_string(), "pacman -S code".to_string());
                    m.insert("fedora".to_string(), "dnf install code".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install Microsoft.VisualStudioCode".to_string(),
                    );
                    m
                },
                capabilities: vec![
                    ToolCapability::Gui,
                    ToolCapability::LanguageServer,
                    ToolCapability::Debugger,
                    ToolCapability::Formatter,
                ],
                path_hints: vec![
                    "/usr/bin/code".to_string(),
                    "C:\\Users\\*\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe"
                        .to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "vim".to_string(),
                display_name: "Vim".to_string(),
                category: ToolCategory::Editor,
                description: "Highly configurable text editor".to_string(),
                homepage: Some("https://www.vim.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install vim".to_string());
                    m.insert("arch".to_string(), "pacman -S vim".to_string());
                    m.insert("fedora".to_string(), "dnf install vim".to_string());
                    m.insert("windows".to_string(), "winget install Vim.Vim".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/vim".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "nvim".to_string(),
                display_name: "Neovim".to_string(),
                category: ToolCategory::Editor,
                description: "Modern Vim-based editor".to_string(),
                homepage: Some("https://neovim.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install neovim".to_string());
                    m.insert("arch".to_string(), "pacman -S neovim".to_string());
                    m.insert("fedora".to_string(), "dnf install neovim".to_string());
                    m.insert("windows".to_string(), "winget install Neovim.Neovim".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::LanguageServer],
                path_hints: vec!["/usr/bin/nvim".to_string()],
                required_for: vec![],
            },
            // Version Control
            ToolDefinition {
                name: "git".to_string(),
                display_name: "Git".to_string(),
                category: ToolCategory::VersionControl,
                description: "Distributed version control system".to_string(),
                homepage: Some("https://git-scm.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install git".to_string());
                    m.insert("arch".to_string(), "pacman -S git".to_string());
                    m.insert("fedora".to_string(), "dnf install git".to_string());
                    m.insert("windows".to_string(), "winget install Git.Git".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Gui],
                path_hints: vec![
                    "/usr/bin/git".to_string(),
                    "C:\\Program Files\\Git\\bin\\git.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "gh".to_string(),
                display_name: "GitHub CLI".to_string(),
                category: ToolCategory::VersionControl,
                description: "GitHub command-line tool".to_string(),
                homepage: Some("https://cli.github.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install gh".to_string());
                    m.insert("arch".to_string(), "pacman -S github-cli".to_string());
                    m.insert("fedora".to_string(), "dnf install gh".to_string());
                    m.insert("windows".to_string(), "winget install GitHub.cli".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec!["/usr/bin/gh".to_string()],
                required_for: vec!["git".to_string()],
            },
            // Containers
            ToolDefinition {
                name: "docker".to_string(),
                display_name: "Docker".to_string(),
                category: ToolCategory::Container,
                description: "Container platform".to_string(),
                homepage: Some("https://www.docker.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert(
                        "ubuntu".to_string(),
                        "curl -fsSL https://get.docker.com | sh".to_string(),
                    );
                    m.insert("arch".to_string(), "pacman -S docker".to_string());
                    m.insert("fedora".to_string(), "dnf install docker".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install Docker.DockerDesktop".to_string(),
                    );
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::Daemon,
                    ToolCapability::Api,
                ],
                path_hints: vec![
                    "/usr/bin/docker".to_string(),
                    "C:\\Program Files\\Docker\\Docker\\resources\\bin\\docker.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "docker-compose".to_string(),
                display_name: "Docker Compose".to_string(),
                category: ToolCategory::Container,
                description: "Multi-container Docker applications".to_string(),
                homepage: Some("https://docs.docker.com/compose/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install docker-compose-plugin".to_string());
                    m.insert("arch".to_string(), "pacman -S docker-compose".to_string());
                    m.insert("fedora".to_string(), "dnf install docker-compose".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec![
                    "/usr/bin/docker-compose".to_string(),
                    "/usr/libexec/docker/cli-plugins/docker-compose".to_string(),
                ],
                required_for: vec!["docker".to_string()],
            },
            ToolDefinition {
                name: "podman".to_string(),
                display_name: "Podman".to_string(),
                category: ToolCategory::Container,
                description: "Daemonless container engine".to_string(),
                homepage: Some("https://podman.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install podman".to_string());
                    m.insert("arch".to_string(), "pacman -S podman".to_string());
                    m.insert("fedora".to_string(), "dnf install podman".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Daemon],
                path_hints: vec!["/usr/bin/podman".to_string()],
                required_for: vec![],
            },
            // Orchestration
            ToolDefinition {
                name: "kubectl".to_string(),
                display_name: "kubectl".to_string(),
                category: ToolCategory::Orchestration,
                description: "Kubernetes command-line tool".to_string(),
                homepage: Some("https://kubernetes.io/docs/reference/kubectl/".to_string()),
                version_args: vec!["version".to_string(), "--client".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install kubectl --classic".to_string());
                    m.insert("arch".to_string(), "pacman -S kubectl".to_string());
                    m.insert("fedora".to_string(), "dnf install kubectl".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install Kubernetes.kubectl".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec![
                    "/usr/bin/kubectl".to_string(),
                    "C:\\Program Files\\kubectl\\kubectl.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "helm".to_string(),
                display_name: "Helm".to_string(),
                category: ToolCategory::Orchestration,
                description: "Kubernetes package manager".to_string(),
                homepage: Some("https://helm.sh/".to_string()),
                version_args: vec!["version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install helm --classic".to_string());
                    m.insert("arch".to_string(), "pacman -S helm".to_string());
                    m.insert("fedora".to_string(), "dnf install helm".to_string());
                    m.insert("windows".to_string(), "winget install Helm.Helm".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/helm".to_string()],
                required_for: vec!["kubectl".to_string()],
            },
            // Languages
            ToolDefinition {
                name: "node".to_string(),
                display_name: "Node.js".to_string(),
                category: ToolCategory::Language,
                description: "JavaScript runtime".to_string(),
                homepage: Some("https://nodejs.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash - && apt install -y nodejs".to_string());
                    m.insert("arch".to_string(), "pacman -S nodejs npm".to_string());
                    m.insert("fedora".to_string(), "dnf install nodejs".to_string());
                    m.insert("windows".to_string(), "winget install OpenJS.NodeJS.LTS".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::PackageManager,
                    ToolCapability::Debugger,
                ],
                path_hints: vec![
                    "/usr/bin/node".to_string(),
                    "C:\\Program Files\\nodejs\\node.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "npm".to_string(),
                display_name: "npm".to_string(),
                category: ToolCategory::PackageManager,
                description: "Node package manager".to_string(),
                homepage: Some("https://www.npmjs.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: HashMap::new(),
                capabilities: vec![ToolCapability::PackageManager],
                path_hints: vec!["/usr/bin/npm".to_string()],
                required_for: vec!["node".to_string()],
            },
            ToolDefinition {
                name: "pnpm".to_string(),
                display_name: "pnpm".to_string(),
                category: ToolCategory::PackageManager,
                description: "Fast, disk-space efficient package manager".to_string(),
                homepage: Some("https://pnpm.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("all".to_string(), "npm install -g pnpm".to_string());
                    m.insert("windows".to_string(), "winget install pnpm.pnpm".to_string());
                    m
                },
                capabilities: vec![ToolCapability::PackageManager],
                path_hints: vec!["/usr/bin/pnpm".to_string()],
                required_for: vec!["node".to_string()],
            },
            ToolDefinition {
                name: "python3".to_string(),
                display_name: "Python 3".to_string(),
                category: ToolCategory::Language,
                description: "Python programming language".to_string(),
                homepage: Some("https://www.python.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install python3 python3-pip".to_string());
                    m.insert("arch".to_string(), "pacman -S python python-pip".to_string());
                    m.insert("fedora".to_string(), "dnf install python3 python3-pip".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install Python.Python.3.12".to_string(),
                    );
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::PackageManager,
                    ToolCapability::Debugger,
                    ToolCapability::LanguageServer,
                ],
                path_hints: vec![
                    "/usr/bin/python3".to_string(),
                    "C:\\Users\\*\\AppData\\Local\\Programs\\Python\\Python312\\python.exe"
                        .to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "rustc".to_string(),
                display_name: "Rust Compiler".to_string(),
                category: ToolCategory::Language,
                description: "Rust programming language compiler".to_string(),
                homepage: Some("https://www.rust-lang.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert(
                        "all".to_string(),
                        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
                            .to_string(),
                    );
                    m.insert("ubuntu".to_string(), "apt install rustc cargo".to_string());
                    m.insert("arch".to_string(), "pacman -S rust".to_string());
                    m.insert("fedora".to_string(), "dnf install rust".to_string());
                    m.insert("windows".to_string(), "winget install Rustlang.Rust".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::BuildSystem,
                    ToolCapability::LanguageServer,
                ],
                path_hints: vec![
                    "/usr/bin/rustc".to_string(),
                    "C:\\Users\\*\\.cargo\\bin\\rustc.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "cargo".to_string(),
                display_name: "Cargo".to_string(),
                category: ToolCategory::BuildTool,
                description: "Rust package manager and build tool".to_string(),
                homepage: Some("https://doc.rust-lang.org/cargo/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: HashMap::new(),
                capabilities: vec![ToolCapability::BuildSystem, ToolCapability::PackageManager],
                path_hints: vec![
                    "/usr/bin/cargo".to_string(),
                    "C:\\Users\\*\\.cargo\\bin\\cargo.exe".to_string(),
                ],
                required_for: vec!["rustc".to_string()],
            },
            ToolDefinition {
                name: "go".to_string(),
                display_name: "Go".to_string(),
                category: ToolCategory::Language,
                description: "Go programming language".to_string(),
                homepage: Some("https://golang.org/".to_string()),
                version_args: vec!["version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install go --classic".to_string());
                    m.insert("arch".to_string(), "pacman -S go".to_string());
                    m.insert("fedora".to_string(), "dnf install golang".to_string());
                    m.insert("windows".to_string(), "winget install GoLang.Go".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::BuildSystem,
                    ToolCapability::LanguageServer,
                ],
                path_hints: vec![
                    "/usr/bin/go".to_string(),
                    "C:\\Program Files\\Go\\bin\\go.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "java".to_string(),
                display_name: "Java".to_string(),
                category: ToolCategory::Language,
                description: "Java runtime".to_string(),
                homepage: Some("https://www.java.com/".to_string()),
                version_args: vec!["-version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install openjdk-21-jdk".to_string());
                    m.insert("arch".to_string(), "pacman -S jdk-openjdk".to_string());
                    m.insert("fedora".to_string(), "dnf install java-21-openjdk".to_string());
                    m.insert("windows".to_string(), "winget install Oracle.JDK.21".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::Daemon,
                    ToolCapability::Debugger,
                ],
                path_hints: vec![
                    "/usr/bin/java".to_string(),
                    "C:\\Program Files\\Java\\jdk-21\\bin\\java.exe".to_string(),
                ],
                required_for: vec![],
            },
            // Build Tools
            ToolDefinition {
                name: "make".to_string(),
                display_name: "GNU Make".to_string(),
                category: ToolCategory::BuildTool,
                description: "Build automation tool".to_string(),
                homepage: Some("https://www.gnu.org/software/make/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install build-essential".to_string());
                    m.insert("arch".to_string(), "pacman -S make".to_string());
                    m.insert("fedora".to_string(), "dnf install make".to_string());
                    m.insert("windows".to_string(), "winget install GnuWin32.Make".to_string());
                    m
                },
                capabilities: vec![ToolCapability::BuildSystem],
                path_hints: vec!["/usr/bin/make".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "cmake".to_string(),
                display_name: "CMake".to_string(),
                category: ToolCategory::BuildTool,
                description: "Cross-platform build system".to_string(),
                homepage: Some("https://cmake.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install cmake".to_string());
                    m.insert("arch".to_string(), "pacman -S cmake".to_string());
                    m.insert("fedora".to_string(), "dnf install cmake".to_string());
                    m.insert("windows".to_string(), "winget install Kitware.CMake".to_string());
                    m
                },
                capabilities: vec![ToolCapability::BuildSystem],
                path_hints: vec!["/usr/bin/cmake".to_string()],
                required_for: vec![],
            },
            // Databases
            ToolDefinition {
                name: "psql".to_string(),
                display_name: "PostgreSQL Client".to_string(),
                category: ToolCategory::Database,
                description: "PostgreSQL interactive terminal".to_string(),
                homepage: Some("https://www.postgresql.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install postgresql-client".to_string());
                    m.insert("arch".to_string(), "pacman -S postgresql".to_string());
                    m.insert("fedora".to_string(), "dnf install postgresql".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install PostgreSQL.PostgreSQL".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/psql".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "mysql".to_string(),
                display_name: "MySQL Client".to_string(),
                category: ToolCategory::Database,
                description: "MySQL command-line client".to_string(),
                homepage: Some("https://www.mysql.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install mysql-client".to_string());
                    m.insert("arch".to_string(), "pacman -S mariadb-clients".to_string());
                    m.insert("fedora".to_string(), "dnf install mysql".to_string());
                    m.insert("windows".to_string(), "winget install Oracle.MySQL".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/mysql".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "redis-cli".to_string(),
                display_name: "Redis CLI".to_string(),
                category: ToolCategory::Database,
                description: "Redis command-line interface".to_string(),
                homepage: Some("https://redis.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install redis-tools".to_string());
                    m.insert("arch".to_string(), "pacman -S redis".to_string());
                    m.insert("fedora".to_string(), "dnf install redis".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/redis-cli".to_string()],
                required_for: vec![],
            },
            // Cloud
            ToolDefinition {
                name: "aws".to_string(),
                display_name: "AWS CLI v2".to_string(),
                category: ToolCategory::Cloud,
                description: "Amazon Web Services command-line interface".to_string(),
                homepage: Some("https://aws.amazon.com/cli/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "curl 'https://awscli.amazonaws.com/awscli-exe-linux-x86_64.zip' -o 'awscliv2.zip' && unzip awscliv2.zip && sudo ./aws/install".to_string());
                    m.insert("windows".to_string(), "winget install Amazon.AWSCLI".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec!["/usr/local/bin/aws".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "az".to_string(),
                display_name: "Azure CLI".to_string(),
                category: ToolCategory::Cloud,
                description: "Microsoft Azure command-line interface".to_string(),
                homepage: Some("https://docs.microsoft.com/cli/azure/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert(
                        "ubuntu".to_string(),
                        "curl -sL https://aka.ms/InstallAzureCLIDeb | sudo bash".to_string(),
                    );
                    m.insert(
                        "windows".to_string(),
                        "winget install Microsoft.AzureCLI".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec!["/usr/bin/az".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "gcloud".to_string(),
                display_name: "Google Cloud SDK".to_string(),
                category: ToolCategory::Cloud,
                description: "Google Cloud command-line tools".to_string(),
                homepage: Some("https://cloud.google.com/sdk".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "echo 'deb [signed-by=/usr/share/keyrings/cloud.google.gpg] https://packages.cloud.google.com/apt cloud-sdk main' | sudo tee -a /etc/apt/sources.list.d/google-cloud-sdk.list && curl https://packages.cloud.google.com/apt/doc/apt-key.gpg | sudo apt-key --keyring /usr/share/keyrings/cloud.google.gpg add - && sudo apt update && sudo apt install google-cloud-sdk".to_string());
                    m.insert("windows".to_string(), "winget install Google.CloudSDK".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Api],
                path_hints: vec!["/usr/bin/gcloud".to_string()],
                required_for: vec![],
            },
            // Monitoring
            ToolDefinition {
                name: "htop".to_string(),
                display_name: "htop".to_string(),
                category: ToolCategory::Monitoring,
                description: "Interactive process viewer".to_string(),
                homepage: Some("https://htop.dev/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install htop".to_string());
                    m.insert("arch".to_string(), "pacman -S htop".to_string());
                    m.insert("fedora".to_string(), "dnf install htop".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Gui],
                path_hints: vec!["/usr/bin/htop".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "btop".to_string(),
                display_name: "btop++".to_string(),
                category: ToolCategory::Monitoring,
                description: "Modern resource monitor".to_string(),
                homepage: Some("https://github.com/aristocratos/btop".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install btop".to_string());
                    m.insert("arch".to_string(), "pacman -S btop".to_string());
                    m.insert("fedora".to_string(), "dnf install btop".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Gui],
                path_hints: vec!["/usr/bin/btop".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "prometheus".to_string(),
                display_name: "Prometheus".to_string(),
                category: ToolCategory::Monitoring,
                description: "Monitoring and alerting toolkit".to_string(),
                homepage: Some("https://prometheus.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install prometheus".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Daemon, ToolCapability::Api],
                path_hints: vec!["/usr/bin/prometheus".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "grafana".to_string(),
                display_name: "Grafana".to_string(),
                category: ToolCategory::Monitoring,
                description: "Observability platform".to_string(),
                homepage: Some("https://grafana.com/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install grafana".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Daemon,
                    ToolCapability::Gui,
                    ToolCapability::Api,
                ],
                path_hints: vec!["/usr/bin/grafana".to_string()],
                required_for: vec![],
            },
            // Network
            ToolDefinition {
                name: "curl".to_string(),
                display_name: "cURL".to_string(),
                category: ToolCategory::Network,
                description: "Command-line tool for transferring data with URLs".to_string(),
                homepage: Some("https://curl.se/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install curl".to_string());
                    m.insert("arch".to_string(), "pacman -S curl".to_string());
                    m.insert("fedora".to_string(), "dnf install curl".to_string());
                    m.insert("windows".to_string(), "winget install cURL.cURL".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/curl".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "wget".to_string(),
                display_name: "Wget".to_string(),
                category: ToolCategory::Network,
                description: "Network downloader".to_string(),
                homepage: Some("https://www.gnu.org/software/wget/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install wget".to_string());
                    m.insert("arch".to_string(), "pacman -S wget".to_string());
                    m.insert("fedora".to_string(), "dnf install wget".to_string());
                    m.insert("windows".to_string(), "winget install GnuWin32.Wget".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/wget".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "ssh".to_string(),
                display_name: "OpenSSH Client".to_string(),
                category: ToolCategory::Network,
                description: "Secure Shell client".to_string(),
                homepage: Some("https://www.openssh.com/".to_string()),
                version_args: vec!["-V".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install openssh-client".to_string());
                    m.insert("arch".to_string(), "pacman -S openssh".to_string());
                    m.insert("fedora".to_string(), "dnf install openssh".to_string());
                    m.insert("windows".to_string(), "winget install OpenSSH.OpenSSH".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::Daemon],
                path_hints: vec![
                    "/usr/bin/ssh".to_string(),
                    "C:\\Windows\\System32\\OpenSSH\\ssh.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "rsync".to_string(),
                display_name: "rsync".to_string(),
                category: ToolCategory::Network,
                description: "Fast, versatile file synchronization tool".to_string(),
                homepage: Some("https://rsync.samba.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install rsync".to_string());
                    m.insert("arch".to_string(), "pacman -S rsync".to_string());
                    m.insert("fedora".to_string(), "dnf install rsync".to_string());
                    m.insert("windows".to_string(), "winget install cwRsync.cwRsync".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/rsync".to_string()],
                required_for: vec![],
            },
            // Security
            ToolDefinition {
                name: "gpg".to_string(),
                display_name: "GnuPG".to_string(),
                category: ToolCategory::Security,
                description: "GNU Privacy Guard".to_string(),
                homepage: Some("https://gnupg.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install gnupg".to_string());
                    m.insert("arch".to_string(), "pacman -S gnupg".to_string());
                    m.insert("fedora".to_string(), "dnf install gnupg".to_string());
                    m.insert("windows".to_string(), "winget install GnuPG.GnuPG".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/gpg".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "age".to_string(),
                display_name: "age".to_string(),
                category: ToolCategory::Security,
                description: "Simple, modern file encryption".to_string(),
                homepage: Some("https://github.com/FiloSottile/age".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install age".to_string());
                    m.insert("arch".to_string(), "pacman -S age".to_string());
                    m.insert("fedora".to_string(), "dnf install age".to_string());
                    m.insert("windows".to_string(), "winget install FiloSottile.age".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/age".to_string()],
                required_for: vec![],
            },
            // Virtualization
            ToolDefinition {
                name: "vboxmanage".to_string(),
                display_name: "VirtualBox".to_string(),
                category: ToolCategory::Virtualization,
                description: "Oracle VM VirtualBox".to_string(),
                homepage: Some("https://www.virtualbox.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install virtualbox".to_string());
                    m.insert("arch".to_string(), "pacman -S virtualbox".to_string());
                    m.insert("fedora".to_string(), "dnf install virtualbox".to_string());
                    m.insert("windows".to_string(), "winget install Oracle.VirtualBox".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::Gui,
                    ToolCapability::Daemon,
                ],
                path_hints: vec![
                    "/usr/bin/vboxmanage".to_string(),
                    "C:\\Program Files\\Oracle\\VirtualBox\\VBoxManage.exe".to_string(),
                ],
                required_for: vec![],
            },
            ToolDefinition {
                name: "virsh".to_string(),
                display_name: "libvirt (virsh)".to_string(),
                category: ToolCategory::Virtualization,
                description: "Virtualization management".to_string(),
                homepage: Some("https://libvirt.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert(
                        "ubuntu".to_string(),
                        "apt install libvirt-clients qemu-kvm".to_string(),
                    );
                    m.insert("arch".to_string(), "pacman -S libvirt qemu".to_string());
                    m.insert("fedora".to_string(), "dnf install libvirt qemu".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::Daemon,
                    ToolCapability::Api,
                ],
                path_hints: vec!["/usr/bin/virsh".to_string()],
                required_for: vec![],
            },
            // Desktop
            ToolDefinition {
                name: "flatpak".to_string(),
                display_name: "Flatpak".to_string(),
                category: ToolCategory::Desktop,
                description: "Universal Linux app distribution".to_string(),
                homepage: Some("https://flatpak.org/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install flatpak".to_string());
                    m.insert("arch".to_string(), "pacman -S flatpak".to_string());
                    m.insert("fedora".to_string(), "dnf install flatpak".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli, ToolCapability::PackageManager],
                path_hints: vec!["/usr/bin/flatpak".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "snap".to_string(),
                display_name: "Snap".to_string(),
                category: ToolCategory::Desktop,
                description: "Universal Linux packages".to_string(),
                homepage: Some("https://snapcraft.io/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install snapd".to_string());
                    m
                },
                capabilities: vec![
                    ToolCapability::Cli,
                    ToolCapability::PackageManager,
                    ToolCapability::Daemon,
                ],
                path_hints: vec!["/usr/bin/snap".to_string()],
                required_for: vec![],
            },
            // Utilities
            ToolDefinition {
                name: "jq".to_string(),
                display_name: "jq".to_string(),
                category: ToolCategory::Utility,
                description: "Lightweight JSON processor".to_string(),
                homepage: Some("https://jqlang.github.io/jq/".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install jq".to_string());
                    m.insert("arch".to_string(), "pacman -S jq".to_string());
                    m.insert("fedora".to_string(), "dnf install jq".to_string());
                    m.insert("windows".to_string(), "winget install jqlang.jq".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/jq".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "yq".to_string(),
                display_name: "yq".to_string(),
                category: ToolCategory::Utility,
                description: "YAML processor (like jq)".to_string(),
                homepage: Some("https://github.com/mikefarah/yq".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "snap install yq".to_string());
                    m.insert("arch".to_string(), "pacman -S yq".to_string());
                    m.insert("fedora".to_string(), "dnf install yq".to_string());
                    m.insert("windows".to_string(), "winget install MikeFarah.yq".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/yq".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "fzf".to_string(),
                display_name: "fzf".to_string(),
                category: ToolCategory::Utility,
                description: "Fuzzy finder for command-line".to_string(),
                homepage: Some("https://github.com/junegunn/fzf".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install fzf".to_string());
                    m.insert("arch".to_string(), "pacman -S fzf".to_string());
                    m.insert("fedora".to_string(), "dnf install fzf".to_string());
                    m.insert("windows".to_string(), "winget install junegunn.fzf".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/fzf".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "rg".to_string(),
                display_name: "ripgrep".to_string(),
                category: ToolCategory::Utility,
                description: "Fast text search (like grep)".to_string(),
                homepage: Some("https://github.com/BurntSushi/ripgrep".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install ripgrep".to_string());
                    m.insert("arch".to_string(), "pacman -S ripgrep".to_string());
                    m.insert("fedora".to_string(), "dnf install ripgrep".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install BurntSushi.ripgrep".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/rg".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "fd".to_string(),
                display_name: "fd".to_string(),
                category: ToolCategory::Utility,
                description: "Simple, fast file finder".to_string(),
                homepage: Some("https://github.com/sharkdp/fd".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install fd-find".to_string());
                    m.insert("arch".to_string(), "pacman -S fd".to_string());
                    m.insert("fedora".to_string(), "dnf install fd-find".to_string());
                    m.insert("windows".to_string(), "winget install sharkdp.fd".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/fd".to_string(), "/usr/bin/fdfind".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "bat".to_string(),
                display_name: "bat".to_string(),
                category: ToolCategory::Utility,
                description: "cat clone with syntax highlighting".to_string(),
                homepage: Some("https://github.com/sharkdp/bat".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install bat".to_string());
                    m.insert("arch".to_string(), "pacman -S bat".to_string());
                    m.insert("fedora".to_string(), "dnf install bat".to_string());
                    m.insert("windows".to_string(), "winget install sharkdp.bat".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/bat".to_string(), "/usr/bin/batcat".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "eza".to_string(),
                display_name: "eza".to_string(),
                category: ToolCategory::Utility,
                description: "Modern ls replacement".to_string(),
                homepage: Some("https://github.com/eza-community/eza".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "cargo install eza".to_string());
                    m.insert("arch".to_string(), "pacman -S eza".to_string());
                    m.insert("fedora".to_string(), "dnf install eza".to_string());
                    m.insert("windows".to_string(), "winget install eza-community.eza".to_string());
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/eza".to_string()],
                required_for: vec![],
            },
            ToolDefinition {
                name: "zoxide".to_string(),
                display_name: "zoxide".to_string(),
                category: ToolCategory::Utility,
                description: "Smart cd replacement".to_string(),
                homepage: Some("https://github.com/ajeetdsouza/zoxide".to_string()),
                version_args: vec!["--version".to_string()],
                install_commands: {
                    let mut m = HashMap::new();
                    m.insert("ubuntu".to_string(), "apt install zoxide".to_string());
                    m.insert("arch".to_string(), "pacman -S zoxide".to_string());
                    m.insert("fedora".to_string(), "dnf install zoxide".to_string());
                    m.insert(
                        "windows".to_string(),
                        "winget install ajeetdsouza.zoxide".to_string(),
                    );
                    m
                },
                capabilities: vec![ToolCapability::Cli],
                path_hints: vec!["/usr/bin/zoxide".to_string()],
                required_for: vec![],
            },
        ];

        for tool in tools {
            map.insert(tool.name.clone(), tool);
        }
    }

    pub async fn scan(&self, deep: bool) -> Result<ScanResult> {
        let start = std::time::Instant::now();
        let known_tools = self.known_tools.lock().await;
        let mut tools = Vec::new();
        let mut categories: HashMap<ToolCategory, Vec<ToolInfo>> = HashMap::new();

        for (name, def) in known_tools.iter() {
            let (is_installed, path, version) = Self::detect_tool(&def).await;
            let is_available = Self::is_in_path(name).await;

            let info = ToolInfo {
                name: name.clone(),
                display_name: def.display_name.clone(),
                category: def.category.clone(),
                version,
                path,
                description: def.description.clone(),
                homepage: def.homepage.clone(),
                install_command: Self::get_install_command(&def),
                detected_at: Local::now(),
                is_installed,
                is_available,
                capabilities: def.capabilities.clone(),
            };

            categories.entry(def.category.clone()).or_default().push(info.clone());
            tools.push(info);
        }

        // Deep scan for additional tools
        if deep {
            let extra = Self::deep_scan().await;
            for info in extra {
                categories.entry(info.category.clone()).or_default().push(info.clone());
                tools.push(info);
            }
        }

        let summary = Self::generate_summary(&tools);
        let scan_duration = start.elapsed().as_millis() as u64;

        let result = ScanResult {
            tools,
            categories,
            summary,
            scanned_at: Local::now(),
            scan_duration_ms: scan_duration,
        };

        *self.cache.lock().await = Some(result.clone());
        Ok(result)
    }

    async fn detect_tool(def: &ToolDefinition) -> (bool, Option<PathBuf>, Option<String>) {
        // Try standard PATH lookup first
        if let Ok(path) = which(&def.name) {
            let version = Self::get_version(&def.name, &def.version_args).await;
            return (true, Some(path), version);
        }

        // Try path hints
        for hint in &def.path_hints {
            let expanded = Self::expand_path(hint);
            if expanded.exists() {
                let version =
                    Self::get_version(expanded.to_str().unwrap_or(&def.name), &def.version_args)
                        .await;
                return (true, Some(expanded), version);
            }
        }

        // Try common locations
        let common_paths = Self::get_common_paths(&def.name);
        for path in common_paths {
            if path.exists() {
                let version =
                    Self::get_version(path.to_str().unwrap_or(&def.name), &def.version_args).await;
                return (true, Some(path), version);
            }
        }

        (false, None, None)
    }

    async fn is_in_path(name: &str) -> bool {
        which(name).is_ok()
    }

    async fn get_version(name: &str, args: &[String]) -> Option<String> {
        let output = TokioCommand::new(name).args(args).output().await.ok()?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            // Extract first line with version-like pattern
            for line in stdout.lines() {
                if line.chars().any(|c| c.is_ascii_digit())
                    && (line.contains('.') || line.contains('v'))
                {
                    return Some(line.trim().to_string());
                }
            }
            Some(stdout.lines().next()?.trim().to_string())
        } else {
            None
        }
    }

    fn expand_path(path: &str) -> PathBuf {
        let path = path
            .replace("$HOME", &std::env::var("HOME").unwrap_or_default())
            .replace("$USERPROFILE", &std::env::var("USERPROFILE").unwrap_or_default())
            .replace("%USERPROFILE%", &std::env::var("USERPROFILE").unwrap_or_default())
            .replace("~", &std::env::var("HOME").unwrap_or_default());
        PathBuf::from(path)
    }

    fn get_common_paths(name: &str) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        #[cfg(target_os = "windows")]
        {
            paths.push(PathBuf::from(format!("C:\\Program Files\\{}\\{}.exe", name, name)));
            paths.push(PathBuf::from(format!("C:\\Program Files (x86)\\{}\\{}.exe", name, name)));
            if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
                paths.push(PathBuf::from(format!("{}\\{}\\{}.exe", localappdata, name, name)));
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            paths.push(PathBuf::from(format!("/usr/bin/{}", name)));
            paths.push(PathBuf::from(format!("/usr/local/bin/{}", name)));
            paths.push(PathBuf::from(format!("/opt/{}/bin/{}", name, name)));
            if let Ok(home) = std::env::var("HOME") {
                paths.push(PathBuf::from(format!("{}/.local/bin/{}", home, name)));
                paths.push(PathBuf::from(format!("{}/.cargo/bin/{}", home, name)));
            }
        }
        paths
    }

    fn get_install_command(def: &ToolDefinition) -> Option<String> {
        let os = Self::detect_os();
        def.install_commands.get(&os).or_else(|| def.install_commands.get("all")).cloned()
    }

    fn detect_os() -> String {
        #[cfg(target_os = "windows")]
        return "windows".to_string();
        #[cfg(target_os = "linux")]
        {
            // Try to detect distro
            if Path::new("/etc/os-release").exists() {
                if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
                    if content.contains("ubuntu") || content.contains("debian") {
                        return "ubuntu".to_string();
                    }
                    if content.contains("arch") {
                        return "arch".to_string();
                    }
                    if content.contains("fedora") {
                        return "fedora".to_string();
                    }
                }
            }
            "linux".to_string()
        }
        #[cfg(target_os = "macos")]
        return "macos".to_string();
    }

    async fn deep_scan() -> Vec<ToolInfo> {
        let mut extra = Vec::new();

        // Scan common binary directories
        #[cfg(not(target_os = "windows"))]
        let dirs =
            vec!["/usr/bin", "/usr/local/bin", "/opt", "/snap/bin", "/var/lib/flatpak/exports/bin"];

        #[cfg(target_os = "windows")]
        let dirs = vec!["C:\\Program Files", "C:\\Program Files (x86)", "C:\\Windows\\System32"];

        for dir in dirs {
            let walker = WalkDir::new(dir).max_depth(3).into_iter().filter_map(|e| e.ok());
            for entry in walker {
                if !entry.file_type().is_file() {
                    continue;
                }

                #[cfg(not(target_os = "windows"))]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let executable = entry
                        .metadata()
                        .map(|m| m.permissions().mode() & 0o111 != 0)
                        .unwrap_or(false);

                    if executable {
                        if let Some(name) = entry.file_name().to_str() {
                            if Self::is_interesting_binary(name) {
                                extra.push(ToolInfo {
                                    name: name.to_string(),
                                    display_name: name.to_string(),
                                    category: ToolCategory::Other,
                                    version: None,
                                    path: Some(entry.path().to_path_buf()),
                                    description: format!("Found in {dir}"),
                                    homepage: None,
                                    install_command: None,
                                    detected_at: Local::now(),
                                    is_installed: true,
                                    is_available: false,
                                    capabilities: vec![ToolCapability::Cli],
                                });
                            }
                        }
                    }
                }

                #[cfg(target_os = "windows")]
                {
                    if let Some(name) = entry.file_name().to_str() {
                        if Self::is_interesting_binary(name) {
                            extra.push(ToolInfo {
                                name: name.to_string(),
                                display_name: name.to_string(),
                                category: ToolCategory::Other,
                                version: None,
                                path: Some(entry.path().to_path_buf()),
                                description: format!("Found in {dir}"),
                                homepage: None,
                                install_command: None,
                                detected_at: Local::now(),
                                is_installed: true,
                                is_available: false,
                                capabilities: vec![ToolCapability::Cli],
                            });
                        }
                    }
                }
            }
        }

        extra
    }

    fn is_interesting_binary(name: &str) -> bool {
        let interesting = [
            "docker",
            "kubectl",
            "helm",
            "terraform",
            "ansible",
            "vagrant",
            "node",
            "npm",
            "python",
            "java",
            "go",
            "rustc",
            "cargo",
            "code",
            "vim",
            "nvim",
            "emacs",
            "git",
            "gh",
            "hg",
            "htop",
            "btop",
            "prometheus",
            "grafana",
            "aws",
            "az",
            "gcloud",
            "terraform",
        ];
        interesting.iter().any(|&i| name.contains(i))
    }

    fn generate_summary(tools: &[ToolInfo]) -> ScanSummary {
        let mut by_category = HashMap::new();
        for tool in tools {
            *by_category.entry(tool.category.clone()).or_insert(0) += 1;
        }

        let missing_recommended =
            vec!["git", "docker", "node", "python3", "code", "htop", "jq", "fzf"]
                .into_iter()
                .filter(|name| !tools.iter().any(|t| t.name == *name && t.is_installed))
                .map(|s| s.to_string())
                .collect();

        ScanSummary {
            total_tools: tools.len(),
            installed: tools.iter().filter(|t| t.is_installed).count(),
            available_in_path: tools.iter().filter(|t| t.is_available).count(),
            by_category,
            missing_recommended,
        }
    }

    pub async fn get_tool(&self, name: &str) -> Option<ToolInfo> {
        if let Some(cache) = &*self.cache.lock().await {
            cache.tools.iter().find(|t| t.name == name).cloned()
        } else {
            None
        }
    }

    pub async fn launch_tool(&self, tool_name: &str, args: Vec<String>) -> Result<u32> {
        let tool = self
            .get_tool(tool_name)
            .await
            .ok_or_else(|| anyhow::anyhow!("Tool not found: {}", tool_name))?;

        let path = tool.path.ok_or_else(|| anyhow::anyhow!("Tool path not known"))?;

        let mut cmd = TokioCommand::new(&path);
        cmd.args(&args);
        let child = cmd.spawn()?;
        Ok(child.id().unwrap_or(0))
    }
}
