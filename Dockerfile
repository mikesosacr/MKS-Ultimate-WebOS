# ==============================================================================
# MKS Ultimate WebOS - Dockerfile optimizado multi-stage
# ==============================================================================
#
# Build:
#   docker build -t mks-ultimate-webos:latest .
#
# Run (con X11):
#   docker run --rm -it \
#     -e DISPLAY=$DISPLAY \
#     -v /tmp/.X11-unix:/tmp/.X11-unix \
#     -v $HOME/.config/mks-ultimate-webos:/root/.config/mks-ultimate-webos \
#     --network host \
#     mks-ultimate-webos:latest
#
# Build con compose:
#   docker compose build
# ==============================================================================

# ─────────────────────────────────────────────────────────────────────────────
# STAGE 1: Frontend (Node)
# ─────────────────────────────────────────────────────────────────────────────
FROM node:20-bookworm-slim AS frontend

WORKDIR /app

# Cache de dependencias
COPY package.json package-lock.json* ./
RUN npm ci --no-audit --no-fund

# Código fuente
COPY index.html browser.html terminal.html ssh-manager.html tool-scanner.html installer.html ./
COPY vite.config.ts tsconfig.json tsconfig.node.json tailwind.config.js postcss.config.js ./
COPY src ./src

# Build del frontend
RUN npm run build


# ─────────────────────────────────────────────────────────────────────────────
# STAGE 2: Backend Rust (compilación estática)
# ─────────────────────────────────────────────────────────────────────────────
FROM rust:1-bookworm AS backend

WORKDIR /app

# Dependencias de sistema para Tauri v2 en Linux
RUN apt-get update && apt-get install -y --no-install-recommends \
        libwebkit2gtk-4.1-dev \
        libayatana-appindicator3-dev \
        librsvg2-dev \
        libssl-dev \
        libsqlite3-dev \
        pkg-config \
        build-essential \
        curl \
        wget \
        file \
        desktop-file-utils \
    && rm -rf /var/lib/apt/lists/*

# Cache de cargo
RUN mkdir -p /app/src-tauri/src \
    && echo 'fn main(){}' > /app/src-tauri/src/main.rs \
    && echo 'fn main(){}' > /app/src-tauri/src/lib.rs \
    && echo '' > /app/src-tauri/build.rs \
    && printf '[package]\nname="cache"\nversion="0.1.0"\nedition="2021"\n\n[dependencies]\n' > /app/src-tauri/Cargo.toml \
    && cd /app/src-tauri \
    && cargo fetch

# Código real del backend
COPY src-tauri/ ./src-tauri/

# Compilar (release, optimizado). No usamos --locked porque el stage de
# cache anterior genera un Cargo.lock provisional; el lock real está
# commiteado y verificado por el job rust-check del CI.
RUN cd /app/src-tauri \
    && cargo build --release \
    && strip target/release/mks-ultimate-webos || true


# ─────────────────────────────────────────────────────────────────────────────
# STAGE 3: Runtime mínimo
# ─────────────────────────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="MKS Ultimate WebOS" \
      org.opencontainers.image.description="Aero Glass + Fluent + Zorin 18.1 Native Desktop Environment" \
      org.opencontainers.image.version="1.0.0" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0" \
      org.opencontainers.image.source="https://github.com/mikesosacr/MKS-Ultimate-WebOS"

ENV DEBIAN_FRONTEND=noninteractive \
    DISPLAY=:0 \
    XDG_RUNTIME_DIR=/tmp/runtime-root \
    WEBKIT_DISABLE_COMPOSITING_MODE=1 \
    WEBKIT_DISABLE_DMABUF_RENDERER=1 \
    GDK_BACKEND=x11

# Deps runtime mínimas
RUN apt-get update && apt-get install -y --no-install-recommends \
        libwebkit2gtk-4.1-0 \
        libayatana-appindicator3-1 \
        librsvg2-common \
        libgtk-3-0 \
        libssl3 \
        libsqlite3-0 \
        libglib2.0-0 \
        libx11-6 \
        libxcb1 \
        libxkbcommon0 \
        libatk1.0-0 \
        libatk-bridge2.0-0 \
        libcups2 \
        libdrm2 \
        libgbm1 \
        libpango-1.0-0 \
        libcairo2 \
        libasound2 \
        fonts-liberation \
        fonts-dejavu-core \
        ca-certificates \
        curl \
        git \
        openssh-client \
    && rm -rf /var/lib/apt/lists/*

# Crear usuario no-root con Home
RUN useradd -m -u 1000 -s /bin/bash mks \
    && mkdir -p /tmp/runtime-root \
    && chown -R mks:mks /tmp/runtime-root

WORKDIR /app

# Binario
COPY --from=backend /app/src-tauri/target/release/mks-ultimate-webos /usr/local/bin/mks-ultimate-webos

# Frontend compilado (dist de Vite)
COPY --from=frontend /app/dist /app/dist

# Recursos adicionales
COPY src-tauri/resources /app/resources

# Permisos
RUN chmod +x /usr/local/bin/mks-ultimate-webos \
    && chown -R mks:mks /app

USER mks

EXPOSE 22 5900 8080 9222

ENTRYPOINT ["/usr/local/bin/mks-ultimate-webos"]
CMD ["--new-window"]
