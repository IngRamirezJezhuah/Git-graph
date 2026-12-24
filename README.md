# Git Graph

Herramienta CLI/TUI en Rust y pipeline de GitHub Actions para consultar tu perfil de GitHub, tabla de commits y generar visualizaciones (`JSON` y `SVG`) listas para incrustar en tu `README.md` o consumir desde extensiones externas.

## Requisitos

- [Rust / Cargo](https://rustup.rs/) (para ejecución o compilación local)
- `git` instalado en el sistema (opcional, solo si incluyes repositorios locales con `--local-repo`)
- Un **Personal Access Token (classic)** de GitHub

---

## 1. Cómo generar tu Token de GitHub

1. Inicia sesión en GitHub y haz clic en tu foto de perfil (arriba a la derecha) → **Settings**.
2. En el menú lateral izquierdo, baja hasta **Developer settings**.
3. Entra en **Personal access tokens** → **Tokens (classic)**.
4. Haz clic en **Generate new token** → **Generate new token (classic)**.
5. Configura el token:
   - **Note:** un nombre descriptivo, por ejemplo `git-graph`.
   - **Expiration:** el tiempo que prefieras (ej. `90 days` o `No expiration` para automatizaciones).
   - **Select scopes (permisos):**
     - `read:user` *(obligatorio)*: permite leer tu perfil, seguidores y el calendario de contribuciones.
     - `repo` *(recomendado si quieres contar repositorios privados)*: permite leer tus repos privados y sus commits. Si solo deseas datos públicos, puedes usar `public_repo` en su lugar.
6. Haz clic en **Generate token** y **cópialo inmediatamente** (GitHub no volverá a mostrarlo).

---

## 2. Uso local con `.env`

1. Copia el archivo de ejemplo:

```bash
cp .env.example .env
```

2. Abre `.env` y coloca tu token:

```env
GITHUB_TOKEN=ghp_tu_token_aqui
```

> **Importante:** Nunca subas tu archivo `.env` al repositorio. Ya está incluido en `.gitignore`.

3. Ejecuta el generador para producir `stats.json`:

```bash
cargo run -- generate --out ./dist
```

Opciones útiles:
- `--user <usuario>`: consulta el perfil público de otro usuario.
- `--local-repo <ruta>`: incluye commits locales de un repositorio en tu disco (puedes repetir el flag varias veces).
- `--exclude-private`: oculta repositorios privados y sus commits en la salida.
- `--ci`: omite la lectura de repositorios locales (modo pensado para GitHub Actions).

---

## 3. Uso en GitHub Actions (para forks y automatización)

Si vas a ejecutar `Git-Graph` de forma automática en GitHub Actions:

1. Ve a tu repositorio en GitHub → **Settings**.
2. En el menú izquierdo selecciona **Secrets and variables** → **Actions**.
3. Haz clic en **New repository secret**.
4. Configura el secret:
   - **Name:** `ACCESS_TOKEN`
   - **Secret:** pega tu Personal Access Token generado en el paso 1.
5. Guarda los cambios.

> *(Nota: Se usa `ACCESS_TOKEN` en lugar de `GITHUB_TOKEN` porque GitHub reserva `GITHUB_TOKEN` para el token automático del workflow, el cual no tiene permisos sobre el resto de tus repositorios).*
