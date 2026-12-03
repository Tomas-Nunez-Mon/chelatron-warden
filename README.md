# Chelatron Warden

Gestor de contraseñas y usuarios multiplataforma (Windows, macOS, Linux) construido con **Tauri v2**, **Rust** y **React**, diseñado para funcionar en dos modos independientes:

1. **Modo Personal (Local):** Almacenamiento 100% local en el equipo del usuario mediante SQLite, con llave derivada de la contraseña maestra y clave de recuperación.
2. **Modo Empresa (Self-Hosted en Docker):** Bóveda compartida desplegada en el propio servidor de la empresa mediante Docker Compose (API en Rust + PostgreSQL), con roles (`owner`, `it`, `employee`), auditoría y recuperación de contraseña por correo (SMTP).

## Características principales

- **Multiplataforma de escritorio:** Windows (`.msi`/`.exe`), macOS (`.dmg`) y Linux (`.AppImage`/`.deb`).
- **Historial de contraseñas (versionado):** cada cambio de contraseña crea una nueva versión sin sobrescribir las anteriores.
- **Encriptación selectiva:** solo se encriptan las contraseñas (`AES-256-GCM`); los usuarios, títulos y URLs quedan sin encriptar para búsquedas rápidas.
- **Aislamiento total:** la aplicación no usa ningún servidor central global; cada persona guarda sus datos localmente y cada empresa en su propio servidor.
- **Asistente paso a paso (Wizard):** guía integrada en la app para desplegar, conectar e inicializar el servidor Docker de la empresa.

## Estructura del monorepo

```text
chelatron-warden/
├── docs/ARCHITECTURE.md     # Diseño detallado de arquitectura, seguridad y roadmap
├── crates/
│   ├── vault-core/          # Modelos, roles/permisos y criptografía compartida (Rust)
│   └── vault-server/        # Servidor API para Modo Empresa (Axum + PostgreSQL)
├── docker/                  # Dockerfile, docker-compose.yml y .env.example
└── apps/
    └── desktop/             # App de escritorio (Tauri v2 + React + TypeScript)
```

## Requisitos de desarrollo

- Rust + Cargo
- Node.js + npm
- Docker y Docker Compose (para probar el Modo Empresa)
- En Linux: `webkit2gtk-4.1` y `gtk+-3.0`

## Comandos rápidos

```bash
# Ejecutar tests de la librería compartida (criptografía y permisos)
cargo test -p vault-core

# Levantar el servidor de empresa con Docker
cd docker && cp .env.example .env && docker compose up --build

# Instalar dependencias y correr la app de escritorio en desarrollo
cd apps/desktop && npm install && npm run tauri dev
```

Para ver el plan completo de arquitectura, modelo de datos, seguridad y fases de desarrollo, revisa [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
