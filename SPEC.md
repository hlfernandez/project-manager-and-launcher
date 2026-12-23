# SPEC — Project Manager

**Estado:** deseño aprobado para MVP  
**Plataforma obxectivo:** Linux / KDE Plasma (Wayland e X11)  
**Stack:** Tauri 2 + Rust + Svelte 5 + TypeScript + SQLite  
**Nome do binario:** `project-manager`  
**Identificador:** `io.github.hlfernandez.projectmanager`

> **Nota de implementación (scaffold actual).** O scaffold usa `rusqlite` cun
> `Mutex<Connection>` (non un pool `r2d2`), migracións propias coa táboa
> `schema_migrations` (non `rusqlite_migration`), tipos TypeScript manuais (non
> `tauri-specta`) e busca no frontend. A build recomendada faise en Docker
> (`docker/Dockerfile.build` + `scripts/build-docker.sh`), cunha alternativa
> nativa con `environment.yml`; o único formato de distribución do MVP é
> `.deb`. O resto do documento segue a ser o obxectivo a medio prazo.

---

## 1. Resumo

Aplicación de escritorio local para **catalogar proxectos** (carpetas Git e non Git) e **lanzalos** coas ferramentas habituais:

1. VS Code
2. Dolphin
3. Terminal na carpeta do proxecto
4. Terminal con OpenCode aberto na carpeta do proxecto

A aplicación mantén un catálogo con metadatos propios (nome, tags, notas, favoritos, estado, último acceso) e mostra información básica de Git (rama, estado dirty, último commit). **Non pretende substituír Git, VS Code nin Dolphin**: pretende ser o punto de entrada único e recordar o contexto de cada proxecto.

Todo é local. Non hai telemetría, contas nin chamadas de rede.

---

## 2. Obxectivos

- Ter unha lista única e buscable de todos os proxectos, independentemente de que sexan repos Git.
- Engadir proxectos manualmente ou descubrilos escaneando carpetas raíz.
- Gardar metadatos que hoxe se perden: tags, notas, favorito, arquivado, acción por defecto.
- Lanzar cada proxecto nas cuatro ferramentas cun clic ou co teclado, sempre co directorio de traballo correcto.
- Amosar un resumo lixeiro do estado Git sen reimplementar Git.
- Funcionar ben en KDE Plasma, tanto Wayland como X11, e integrarse co sistema (`.desktop`, menú de Dolphin, atallo global).
- Ser rápido con decenas ou centos de proxectos e non converterse nunha fonte de verdade duplicada do sistema de ficheiros.

---

## 3. Non obxectivos do MVP

- Visor de diffs propio. Os diffs veranse en VS Code, `lazygit` ou ferramenta externa.
- Xestión avanzada de sesións de OpenCode, worktrees ou SDK de OpenCode. A
  acción OpenCode só retoma automaticamente a sesión máis recente do directorio
  ou abre unha nova.
- Operacións Git destructivas ou avanzadas (merge, rebase, push, fetch masivo).
- Sincronización entre máquinas.
- Workspaces ou lanzamento múltiple de varios proxectos á vez.
- Tray icon, KRunner plugin, auto-update.
- Windows e macOS. O deseño non os impide, pero non se proban.
- Editar ficheiros do proxecto.

---

## 4. Decisións de arquitectura

| Decisión | Elección | Motivo |
|---|---|---|
| Framework de escritorio | Tauri 2 | Binario pequeno, Rust no backend, boa integración Linux, WebView do sistema |
| Frontend | Svelte 5 + Vite + TypeScript | Lixeiro, reactividade simple, sen SSR |
| Base de datos | SQLite (WAL) | Local, transaccional, portable, cero servizo |
| Acceso a SQLite | `rusqlite` + pool `r2d2` | Maduro, síncrono, fácil de empaquetar con `bundled` |
| Git | Binario `git` do sistema | Respecta configuración, credenciais, worktrees e hooks; non hai que reimplementar nada |
| Fonte de verdade | Filesystem + Git | A BD é índice, caché e metadatos; todo o derivado pódese reconstruír |
| Lanzamento | `argv` arrays, sen shell | Evita inxección e problemas con espazos/unicode |
| Instancia | Unha soa instancia | Necesario para o menú de Dolphin e o atallo global |
| Ventá | Decoración nativa | Mellor comportamento en Wayland/KDE |
| Tema | Claro/escuro do sistema | Sen dependencias de temas de terceiros |
| i18n | Galego por defecto, textos centralizados | Facilitar inglés despois |

### 4.1. Principio reitor

**A base de datos non é a verdade do sistema de ficheiros.**

- Se unha carpeta desaparece, o proxecto amósase como *missing*; non se borra automaticamente.
- Se un repo cambia de rama, o resumo Git actualízase ao probe.
- Se se move unha carpeta, o proxecto antigo queda como *missing* e o novo pódese engadir. A detección automática por remote é traballo futuro.
- Borrar un proxecto da app **nunca borra ficheiros**.

---

## 5. Stack e dependencias

### 5.1. Backend Rust

- `tauri` 2, `tauri-build` 2
- `tauri-plugin-dialog` (selección de carpetas e gardado de exportacións)
- `tauri-plugin-single-instance` (instancia única e forwarding de `--add`)
- `tauri-plugin-window-state` (tamaño da ventá; en Wayland só tamaño, non posición)
- `rusqlite` con feature `bundled`
- `r2d2` + `r2d2_sqlite`
- `rusqlite_migration` para migracións versionadas
- `tokio` (procesos, timeout, semáforos)
- `walkdir`
- `which`
- `clap` (args de CLI)
- `serde` + `serde_json`
- `thiserror`
- `tracing` + `tracing-subscriber` + `tracing-appender`
- `directories` (rutas XDG)
- `unicode-normalization` (busca sen acentos)
- `tauri-specta` + `specta` (xeración de tipos TypeScript; recomendado)
- Dev: `tempfile`, `assert_fs`

Non se usan `libgit2`/`git2`, `shell` plugin de Tauri nin `fs` plugin de Tauri. O acceso a ficheiros e procesos pasa por código Rust controlado.

### 5.2. Frontend

- `svelte` 5
- `vite`
- `typescript`
- `@sveltejs/vite-plugin-svelte`
- `@tauri-apps/api`
- `@tauri-apps/plugin-dialog`
- `lucide-svelte` (iconas de accións)
- Dev: `vitest`, `@testing-library/svelte` (opcional)

Non se usa SvelteKit. É unha SPA servida por Tauri.

### 5.3. Requisitos de compilación

Debian/Ubuntu:

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Arch:

```bash
sudo pacman -S webkit2gtk-4.1 base-devel curl wget file openssl \
  libayatana-appindicator librsvg
```

Rust estable recente, Node 20+, pnpm 10+.

---

## 6. Estrutura do proxecto

```text
project-manager/
├── SPEC.md
├── README.md
├── package.json
├── pnpm-lock.yaml
├── vite.config.ts
├── svelte.config.js
├── tsconfig.json
├── index.html
├── src/
│   ├── main.ts
│   ├── App.svelte
│   ├── app.css
│   └── lib/
│       ├── api.ts                 # wrapper de invoke()
│       ├── bindings.ts            # xerado por tauri-specta
│       ├── components/
│       │   ├── Sidebar.svelte
│       │   ├── SearchBar.svelte
│       │   ├── ProjectList.svelte
│       │   ├── ProjectRow.svelte
│       │   ├── DetailPanel.svelte
│       │   ├── TagEditor.svelte
│       │   ├── ActionMenu.svelte
│       │   ├── CommandPalette.svelte
│       │   ├── ScanDialog.svelte
│       │   ├── SettingsView.svelte
│       │   ├── SettingsGeneralSection.svelte
│       │   ├── SettingsActionsSection.svelte
│       │   ├── SettingsCatalogSection.svelte
│       │   ├── EmptyState.svelte
│       │   └── Toast.svelte
│       ├── stores/
│       │   ├── projects.svelte.ts
│       │   ├── settings.svelte.ts
│       │   └── toasts.svelte.ts
│       └── i18n/
│           └── gl.ts
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   ├── icons/
│   ├── migrations/
│   │   └── 0001_init.sql
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── state.rs
│       ├── error.rs
│       ├── models.rs
│       ├── commands/
│       │   ├── mod.rs
│       │   ├── projects.rs
│       │   ├── actions.rs
│       │   ├── scan.rs
│       │   ├── launch.rs
│       │   └── settings.rs
│       ├── db/
│       │   ├── mod.rs
│       │   ├── projects.rs
│       │   ├── actions.rs
│       │   ├── settings.rs
│       │   └── search.rs
│       └── services/
│           ├── scanner.rs
│           ├── git.rs
│           ├── launcher.rs
│           ├── terminal.rs
│           ├── environment.rs
│           └── export.rs
├── tests/
│   └── fixtures/
└── packaging/
    ├── project-manager.desktop
    ├── project-manager-servicemenu.desktop
    └── project-manager.svg
```

---

## 7. Modelo de datos

SQLite en `${XDG_DATA_HOME:-~/.local/share}/project-manager/projects.db`.

Pragmas ao abrir cada conexión:

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
PRAGMA synchronous = NORMAL;
```

### 7.1. Esquema inicial (`0001_init.sql`)

```sql
CREATE TABLE actions (
    id            INTEGER PRIMARY KEY,
    slug          TEXT NOT NULL UNIQUE,
    label         TEXT NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('direct', 'terminal')),
    argv_json     TEXT NOT NULL,
    requires_json TEXT NOT NULL DEFAULT '[]',
    enabled       INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    builtin       INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1)),
    sort_order    INTEGER NOT NULL DEFAULT 0,
    shortcut      TEXT,
    source        TEXT NOT NULL DEFAULT 'custom'
                    CHECK (source IN ('builtin', 'custom', 'project-pack')),
    project_id    INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    pack_id       TEXT REFERENCES project_action_packs(id) ON DELETE CASCADE,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

INSERT INTO actions (slug, label, kind, argv_json, requires_json, builtin, sort_order)
VALUES
    ('vscode',   'VS Code',             'direct',   '["code","-n","{path}"]', '["code"]',     1, 10),
    ('dolphin',  'Dolphin',             'direct',   '["dolphin","{path}"]',   '["dolphin"]',  1, 20),
    ('terminal', 'Terminal',            'terminal', '[]',                     '[]',           1, 30),
    ('opencode', 'OpenCode',             'terminal', '["opencode"]',           '["opencode"]', 1, 40);

CREATE TABLE projects (
    id                  INTEGER PRIMARY KEY,
    path                TEXT NOT NULL UNIQUE,
    name                TEXT NOT NULL,
    kind                TEXT NOT NULL DEFAULT 'folder'
                            CHECK (kind IN ('git', 'git-bare', 'folder')),
    tech                TEXT,
    remote_url          TEXT,
    default_branch      TEXT,
    favorite            INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0, 1)),
    archived            INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    notes               TEXT NOT NULL DEFAULT '',
    default_action_slug TEXT REFERENCES actions(slug)
                            ON UPDATE CASCADE ON DELETE SET NULL,
    created_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    last_seen_at        TEXT,
    last_opened_at      TEXT,
    open_count          INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE tags (
    id    INTEGER PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE COLLATE NOCASE,
    color TEXT
);

CREATE TABLE project_tags (
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    tag_id     INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (project_id, tag_id)
);

CREATE TABLE project_hidden_actions (
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    action_slug TEXT NOT NULL REFERENCES actions(slug)
                    ON UPDATE CASCADE ON DELETE CASCADE,
    PRIMARY KEY (project_id, action_slug)
);

CREATE TABLE project_urls (
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    key        TEXT NOT NULL,
    label      TEXT NOT NULL,
    url        TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (project_id, key)
);

CREATE TABLE project_action_packs (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    version    TEXT,
    path       TEXT NOT NULL UNIQUE,
    project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    enabled    INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    loaded_at  TEXT,
    error      TEXT
);

CREATE TABLE scan_roots (
    id           INTEGER PRIMARY KEY,
    path         TEXT NOT NULL UNIQUE,
    max_depth    INTEGER NOT NULL DEFAULT 3,
    enabled      INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    last_scan_at TEXT
);

CREATE TABLE git_cache (
    project_id          INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    branch              TEXT,
    upstream            TEXT,
    ahead               INTEGER NOT NULL DEFAULT 0,
    behind              INTEGER NOT NULL DEFAULT 0,
    dirty_count         INTEGER NOT NULL DEFAULT 0,
    last_commit_at      TEXT,
    last_commit_subject TEXT,
    git_common_dir      TEXT,
    probed_at           TEXT NOT NULL,
    error               TEXT
);

CREATE TABLE launch_events (
    id          INTEGER PRIMARY KEY,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    action_slug TEXT NOT NULL,
    ok          INTEGER NOT NULL CHECK (ok IN (0, 1)),
    error       TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE INDEX idx_projects_name        ON projects(name COLLATE NOCASE);
CREATE INDEX idx_projects_archived    ON projects(archived, favorite);
CREATE INDEX idx_projects_last_opened ON projects(last_opened_at DESC);
CREATE INDEX idx_project_tags_tag     ON project_tags(tag_id);
CREATE INDEX idx_launch_events_time   ON launch_events(project_id, created_at DESC);

INSERT INTO settings (key, value) VALUES
    ('default_action',      'opencode'),
    ('terminal_emulator',   'auto'),
    ('scan_max_depth',      '3'),
    ('scan_follow_symlinks','false'),
    ('probe_ttl_secs',      '300'),
    ('ui.sort',             'last_opened'),
    ('ui.show_archived',    'false'),
    ('ui.locale',           'gl'),
    ('ui.theme',            'system'),
    ('ui.tabs.hidden',      '[]'),
    ('ui.tabs.order',       '["all","favorites","recent","git","folders","dirty","missing","archived"]'),
    ('ui.tabs.custom',      '[]'),
    ('confirm_archive',     'true'),
    ('login_path',          '');
```

As migracións incrementais engaden `session_mode` (0002), `shortcut` +
`project_hidden_actions` (0003), `project_urls` (0004) e
`project_action_packs` + `source`/`project_id`/`pack_id` (0005).

### 7.2. Regras de datos

- `path` gárdase absoluto e canonicalizado (`std::fs::canonicalize`). En Linux distingue maiúsculas.
- Só se admiten rutas UTF-8 no MVP. Rutas non UTF-8 rexéitanse cun erro claro (son raras en Linux doméstico).
- `name` é editable; por defecto é o basename da carpeta.
- `kind`:
  - `git`: repo con working tree.
  - `git-bare`: repo bare; só accións que teñan sentido (terminal).
  - `folder`: carpeta normal.
- `tech` derívase de ficheiros marcadores (ver §8.3) e é informativo.
- `archived` é borrado lóxico. Non existe borrado automático.
- Borrar definitivamente un proxecto só borra a súa fila e metadatos, nunca o directorio.
- `launch_events` consérvanse os últimos 5.000; pódese podar ao arrancar.
- Todas as datas son ISO-8601 UTC en texto.

### 7.3. Busca

Para o MVP, a busca faise en Rust sobre os proxectos cargados desde SQLite:

- Normalización con NFKD, eliminación de diacríticos e minúsculas.
- Coincidencia por nome, ruta, remote, notas e tags.
- Puntuación: prefixo exacto > coincidencia ao comezo do nome > nome > ruta > tags/notas.
- Desempate: favorito, `last_opened_at` descendente, `open_count`, nome.

Con 30-1.000 proxectos isto é suficiente. Se no futuro hai máis de ~2.000, engádese FTS5.

Sintaxe de busca:

```text
rexistro                 busca libre
tag:python               por tag
tech:rust                por tecnoloxía
is:git                   só repos Git
is:folder                só carpetas non Git
is:favorite              favoritos
is:archived              arquivados
is:dirty                 con cambios sen commit
is:missing               ruta inexistente
-tag:old                 exclusión
```

---

## 8. Escaneo de proxectos

### 8.1. Fluxo

1. O usuario engade unha carpeta raíz (`~/opt/git`, por exemplo) ou un proxecto individual.
2. As raíces configúranse en **Axustes → Escaneo** (activar/desactivar, profundidade `1..6`). O escaneo execútase en background usando a profundidade de cada raíz.
3. Créanse ou actualízanse os proxectos atopados.
4. Nunca se sobrescriben campos de usuario: `name`, `notes`, `favorite`, `archived`, tags, `default_action_slug`.
5. Actualízase `last_seen_at`.
6. Os proxectos baixo raíces escaneadas que xa non aparecen non se borran; a UI comproba `path.exists()` e amosa *missing*.

### 8.2. Regras de detección

Un directorio é proxecto se:

- contén `.git` (directorio ou ficheiro de worktree), ou
- contén algún destes marcadores:
  - `pyproject.toml`, `setup.py`
  - `package.json`
  - `Cargo.toml`
  - `go.mod`
  - `pom.xml`, `build.gradle`, `build.gradle.kts`
  - `composer.json`
  - `Gemfile`
  - `*.csproj`, `*.sln`
  - `flake.nix`

Non se considera proxecto por ter só `README.md`, `Makefile` ou `requirements.txt`; eses engádense manualmente se interesan.

Directorios que se saltan sempre:

```text
.git, .hg, .svn, node_modules, target, dist, build, out,
vendor, .venv, venv, env, __pycache__, .cache, .local,
.cargo, .rustup, .gradle, .idea, .vscode, snap
```

Por defecto:

- Non se seguen symlinks.
- Ao atopar un proxecto, non se baixa nel (evita repos aniñados e submodules).
- Os ocultos (`.algo`) sáltanse agás a raíz indicada.
- Erros de permisos lóganse e cóntanse; non abortan o escaneo.

### 8.3. Detección de tecnoloxía

Prioridade determinista:

| Marcador | `tech` |
|---|---|
| `Cargo.toml` | `rust` |
| `go.mod` | `go` |
| `pyproject.toml` / `setup.py` | `python` |
| `package.json` + `tsconfig.json` | `typescript` |
| `package.json` | `node` |
| `pom.xml` / `build.gradle*` | `java` |
| `*.csproj` / `*.sln` | `dotnet` |
| `composer.json` | `php` |
| `Gemfile` | `ruby` |
| `flake.nix` | `nix` |

A UI amosa un badge compacto con cor por tecnoloxía. Non se incrustan logos de terceiros.

### 8.4. Progreso e cancelación

- O escaneo emite eventos `scan://progress` cada 50 directorios ou 100 ms.
- Pódese cancelar desde a UI; o cancelamento é cooperativo (`AtomicBool`).
- Ao rematar: `scan://finished` con `found`, `updated`, `skipped`, `errors`.
- Un escaneo novo cancela o anterior.

### 8.5. Proba Git

Só para proxectos `kind = git`. Concorrencia máxima 6, timeout 3 s por comando.

Comandos:

```bash
git -C <path> rev-parse --show-toplevel
git -C <path> rev-parse --is-bare-repository
git -C <path> config --get remote.origin.url
git -C <path> symbolic-ref --short HEAD
git -C <path> status --porcelain=v2 --branch -z
git -C <path> log -1 --no-show-signature --format=%cI%x00%s
```

Detalles:

- `GIT_OPTIONAL_LOCKS=0` para non interferir.
- `LC_ALL=C` para mensaxes estables; `-z` evita problemas de quoting.
- Nunca se executa `git fetch`, `pull`, `gc` nin hooks.
- `status --porcelain=v2 --branch` dá rama, upstream e ahead/behind.
- `dirty_count` conta entradas que non comezan por `#`.
- Detached HEAD: rama = `HEAD (detached)`.
- Repo sen commits: `last_commit_*` baleiros, sen erro.
- Worktree: `.git` é ficheiro; gárdase `git_common_dir` para agrupalos no futuro.
- Bare repo: `kind = git-bare`; VS Code/Dolphin poden abrir a carpeta pero avísase de que non hai working tree.

O resumo Git é **cache**: se falla, gárdase `error` e a UI amosa “sen datos” sen bloquear.

---

## 9. Lanzador

### 9.1. Modelo de acción

```json
{
  "slug": "opencode",
  "label": "OpenCode",
  "kind": "terminal",
  "argv": ["opencode"],
  "requires": ["opencode"],
  "enabled": true,
  "builtin": true,
  "sort_order": 40,
  "session_mode": "latest_session",
  "shortcut": "4"
}
```

- `kind = direct`: execútase `argv` directamente.
- `kind = terminal`: `argv` execútase dentro do emulador de terminal configurado, co `cwd` do proxecto. Se `argv` está baleiro, ábrese un shell normal.
- `requires`: binarios que deben existir. Se falta algún, a acción aparece desactivada cunha explicación.
- `argv[0]` pode ser un nome no `PATH` ou unha ruta absoluta.
- As accións propias pódense crear, editar e borrar. As integradas pódense
  editar e restaurar, pero non borrar.
- A restauración dunha acción integrada recupera label, kind, argv, requires,
  sort_order e session_mode; conserva `enabled` e `shortcut`.
- Se un `argv` usa `{url:clave}` e o proxecto non ten esa clave, a acción
  aparece desactivada cun motivo.

Placeholders substituídos literalmente en cada elemento de `argv` (nunca nunha string de shell):

```text
{path}    ruta absoluta do proxecto
{name}    nome visible
{branch}  rama actual (pode ser baleira)
{remote}  URL do remote origin (pode ser baleira)
{id}      id numérico
{url:remote}  URL remota do proxecto
{url:local}   URL local do proxecto
{url:<clave>} URL personalizada do proxecto
```

### 9.2. Accións integradas

| Slug | Acción | `kind` | `argv` | Require |
|---|---|---|---|---|
| `vscode` | VS Code | direct | `code -n {path}` | `code` |
| `dolphin` | Dolphin | direct | `dolphin {path}` | `dolphin` |
| `terminal` | Terminal | terminal | *(baleiro)* | terminal |
| `opencode` | OpenCode | terminal | `opencode` (ou `opencode --continue`) | `opencode` |

- Se `session_mode = "latest_session"`, antes de lanzar consúltase
  `opencode session list --format json` no directorio do proxecto e, se hai
  sesións dese directorio, engádese `--continue`. Emprégase `--continue` e non
  `--session <id>` porque Konsole interpreta `--session` como opción propia
  despois de `-e`.

- `code -n` abre ventá nova. Quen prefira reutilizar ventá pode editar a acción.
- `dolphin {path}` abre a carpeta; se Dolphin xa está aberto, decide el.
- A acción por defecto global é `opencode`, configurable globalmente; cada
  proxecto pode ter unha acción por defecto distinta.
- Resolución da acción por defecto:
  1. Acción por defecto do proxecto, se está visible e dispoñible.
  2. Acción por defecto global, se está visible e dispoñible.
  3. Primeira acción visible e dispoñible.
- Teclas `1`-`9` asignables ás accións (únicas). Só se lanzan accións visibles
  e dispoñibles do proxecto seleccionado.
- Visibilidade global: `enabled`. Visibilidade por proxecto: a acción é visible
  se está globalmente activa e non está en `project_hidden_actions`.

### 9.3. Packs de accións por proxecto

Directorio:

```text
~/.config/project-manager/action-packs/*.json
```

Cada pack asóciase a un proxecto pola súa ruta canónica:

```json
{
  "schemaVersion": 1,
  "id": "sing-web-actions",
  "name": "Accións de Sing Web",
  "version": "1.0.0",
  "projectPath": "/home/usuario/proxectos/sing-web",
  "actions": [
    {
      "slug": "web-remote",
      "label": "Web remota",
      "kind": "direct",
      "argv": ["xdg-open", "{url:remote}"],
      "requires": ["xdg-open"]
    }
  ]
}
```

- As accións do pack só aparecen no proxecto indicado.
- Son de só lectura na UI; a fonte de verdade é o JSON.
- O pack pódese activar/desactivar desde o proxecto.
- As accións gárdanse en `actions` con `source = 'project-pack'`,
  `project_id` e `pack_id`.
- O slug interno é `pack:<pack_id>:<slug>` para evitar colisións.
- Se o pack está desactivado, as súas accións aparecen como non activas.
- Ao recargar, actualízanse as definicións; as accións que desaparecen do JSON
  elimínanse. Se o JSON é inválido, non se aplican cambios destrutivos.

### 9.4. Detección de terminal

Configuración `terminal_emulator`:

```text
auto | konsole | alacritty | kitty | wezterm | foot | xterm | gnome-terminal
```

`auto`:

1. Se `$TERMINAL` está definido e existe, úsase.
2. Se `XDG_CURRENT_DESKTOP` contén `KDE`, prefírese `konsole`.
3. Orde de reserva: `konsole`, `alacritty`, `kitty`, `wezterm`, `foot`, `xterm`, `gnome-terminal`.
4. Se non hai ningún, a acción Terminal desactívase.

Adaptadores (exemplos):

| Emulador | Abrir en carpeta | Executar comando |
|---|---|---|
| Konsole | `konsole --workdir {path}` | `konsole --workdir {path} -e <cmd...>` |
| Alacritty | `alacritty --working-directory {path}` | `alacritty --working-directory {path} -e <cmd...>` |
| Kitty | `kitty --directory {path}` | `kitty --directory {path} <cmd...>` |
| WezTerm | `wezterm start --cwd {path}` | `wezterm start --cwd {path} -- <cmd...>` |
| foot | `foot --working-directory {path}` | `foot --working-directory {path} <cmd...>` |
| xterm | `xterm -cd {path}` | `xterm -cd {path} -e <cmd...>` |
| GNOME Terminal | `gnome-terminal --working-directory={path}` | `gnome-terminal --working-directory={path} -- <cmd...>` |

Pode definirse unha plantilla custom en Axustes; usa `{path}` e `{cmd...}`.

### 9.4. Resolución de comandos e `PATH`

Unha app lanzada desde KDE pode non ter o `PATH` do shell de login. Para evitalo:

1. Ao primeiro arranque (ou ao premer “Detectar”), execútase:

   ```bash
   "$SHELL" -lc 'printf %s "$PATH"'
   ```

   cun timeout de 3 s.
2. Gárdase en `settings.login_path`.
3. O lanzador usa `login_path` + `PATH` heredado.
4. `which` resolve cada binario. Se non aparece, a acción desactívase e a UI indica como arranxalo.
5. En Axustes pódese fixar unha ruta absoluta para `code`, `dolphin` ou `opencode`.

### 9.5. Execución

- Validar que o proxecto existe e é un directorio.
- Resolver `argv` e comprobar `requires`.
- `Command::new(argv[0]).args(&argv[1..]).current_dir(path)`.
- En Unix, `process_group(0)` para desacoplar o proceso.
- Non se espera a que remate a aplicación GUI.
- Un fío reaper fai `wait()` para evitar zombis.
- Rexístrase `launch_events` con `ok`, erro e duración mínima.
- Actualízase `last_opened_at` e `open_count` nunha transacción.
- Se falla o spawn, devólvese erro á UI con mensaxe accionable.

### 9.6. Rexistro

- `~/.local/state/project-manager/launch.log` en JSON Lines: timestamp, proxecto, acción, argv resolta, pid, erro.
- Rotación por tamaño (1 MB, 3 ficheiros) ou diaria con retención de 7 días.
- Nunca se rexistran variables de entorno completas.

---

## 10. Integración con KDE

### 10.1. `.desktop`

```ini
[Desktop Entry]
Type=Application
Name=Project Manager
Comment=Xestor e lanzador de proxectos
Exec=project-manager %U
Icon=project-manager
Terminal=false
Categories=Development;Utility;
StartupNotify=true
StartupWMClass=project-manager
```

### 10.2. Menú contextual de Dolphin

Ficheiro `project-manager-servicemenu.desktop` en `~/.local/share/kio/servicemenus/`:

```ini
[Desktop Entry]
Type=Service
X-KDE-ServiceTypes=KonqPopupMenu/Plugin
MimeType=inode/directory;
Actions=addToProjectManager;
X-KDE-Priority=TopLevel

[Desktop Action addToProjectManager]
Name=Engadir a Project Manager
Icon=project-manager
Exec=project-manager --add %f
```

Nota: validar a sintaxe en Plasma 6. É integración opcional, non bloquea o MVP.

### 10.3. Atallo global

Non se implementa un daemon de atallos. Documéntase en KDE:

`System Settings → Shortcuts → Custom Shortcuts → New → Command/URL` con:

```text
project-manager --show
```

### 10.4. Instancia única e CLI

```text
project-manager                 abre ou enfoca a ventá
project-manager --show          abre ou enfoca a ventá
project-manager --add <ruta>    engade un proxecto e mostra a ventá
project-manager --scan [ruta]   escanea a ruta ou as raíces configuradas
project-manager --version
```

Se xa hai unha instancia, o plugin de instancia única recibe os args, executa a acción e enfoca a ventá. Isto é o que fai usable o menú de Dolphin e o atallo global.

---

## 11. UI / UX

### 11.1. Disposición

```text
┌──────────────────────────────────────────────────────────────┐
│ Busca…                    [Actualizar] [Engadir] [Axustes]   │
├──────────────┬───────────────────────────────┬───────────────┤
│ Catálogo ⚙   │  ★ rexistro                   │ Detalle       │
│ Todos        │    ~/opt/git/rexistro         │ Nome          │
│ Favoritos    │    [python] [comida]  main ●  │ Ruta          │
│ Recientes    │                               │ Tags          │
│ Git          │  ★ colonoStats                │ Notas         │
│ Carpetas     │    ~/opt/git/colonoStats      │ Accións       │
│ Con cambios  │    [rust]  main ●             │ Git           │
│ Missing      │                               │               │
│ # Python     │                               │               │
│ Arquivados   │                               │               │
├──────────────┴───────────────────────────────┴───────────────┤
│ 30 proxectos · 26 Git · 4 carpetas · Último escaneo hai 2 min│
└──────────────────────────────────────────────────────────────┘
```

- Barra lateral de 220-240 px con filtros e contadores.
- Lista principal de filas de 52 px.
- Panel de detalle de 320 px, colapsable con `Space`.
- Barra de estado inferior con contadores e progreso de escaneo.
- Ventá inicial 1100×720, mínima 800×520.
- Decoración nativa; non se debuxa unha titlebar custom.

### 11.2. Fila de proxecto

- Icona/badge de tecnoloxía.
- Nome en semibold.
- Ruta relativa a `$HOME` cando sexa posible (`~/opt/git/...`), completa no tooltip.
- Tags como chips (máximo 3 + `+N`).
- Badge de rama se é Git.
- Punto de estado:
  - verde: limpo
  - ámbar: cambios sen commit
  - vermello: ruta missing
  - gris: arquivado ou sen datos
- Estrela de favorito.
- “hai 2 días” para último acceso.
- Clic dereito na fila abre un menú contextual propio: abrir coa acción por
  defecto, copiar ruta, configurar accións, configurar URLs, arquivar e borrar
  metadatos. O menú contextual nativo de WebKit está suprimido.

### 11.3. Detalle

- Nome editable inline.
- Ruta con botóns “Copiar” e “Abrir en Dolphin”.
- Remote (texto copiable; non se abre navegador no MVP).
- Editor de tags con autocompletado.
- Notas con autosave (debounce 500 ms).
- Selector de acción por defecto.
- Catro botóns de lanzamento, co seu atallo.
- Resumo Git: rama, dirty, ahead/behind, último commit, botón “Actualizar”.
- Zona perigosa: arquivar e borrar metadatos (con confirmación).

### 11.4. Busca e filtros

- Busca con debounce de 120 ms.
- Barra lateral e busca combínanse (AND).
- `Ctrl+F` ou `/` enfoca a busca; `Esc` límpaa.
- Resultados ordenados por relevancia; sen busca, pola orde elixida.
- Opcións de orde: nome, último acceso, último commit, engadido.
- Idioma (⚙ → Xeral ou `Ctrl+,`): galego, inglés ou idioma do sistema. Por
  defecto galego; a opción Sistema só acepta galego/inglés e, noutro caso,
  volve a galego.
- Configuración do catálogo (⚙ → Catálogo):
  - Amosar/agochar e reordenar as pestanas fixas.
  - «Todos» é obrigatoria e sempre a primeira.
  - Crear pestanas personalizadas a partir de tags existentes, con varias tags
    e modo «calquera» (OR) ou «todas» (AND).
  - As pestanas personalizadas só contan proxectos activos; os archivados só
    aparecen na pestana «Arquivados».
  - Se a pestana activa se agocha ou se borra, volve a «Todos».
- A configuración persístese en `settings` (`ui.locale`, `ui.theme`,
  `ui.tabs.hidden`, `ui.tabs.order`, `ui.tabs.custom`) e aplícase ao reiniciar.
- Accións (⚙ → Accións): visibilidade global, atallos `1..9`, acción por
  defecto global (tamén en `settings.default_action`) e visibilidade por
  proxecto (`project_hidden_actions`).
- Ao arrancar, amósase primeiro a lista cacheada e despois execútase un probe
  Git en segundo plano. O botón **Actualizar** e `Ctrl+R` forzan ese probe
  masivo (concorrencia máxima 6) e substitúen a lista ao rematar.

### 11.5. Teclado

| Atallo | Acción |
|---|---|
| `Ctrl+K` | Paleta de comandos |
| `Ctrl+F` / `/` | Buscar |
| `Ctrl+N` | Engadir proxecto |
| `Ctrl+R` | Actualizar estado |
| `Ctrl+,` | Abrir axustes |
| `↑` / `↓`, `j` / `k` | Navegar |
| `Enter` | Acción por defecto |
| `1`..`9` | Accións cos atallos configurados |
| `Ctrl+Enter` | Menú de accións |
| `Space` | Amosar/agochar detalle |
| `F2` | Renomear |
| `Delete` | Arquivar (con confirmación) |
| `Ctrl+Shift+A` | Amosar arquivados |
| `Esc` | Limpar busca / pechar panel |

Cando o foco está nun input, os atallos de letra única (`j`, `k`, `1`...) non se aplican.

### 11.6. Paleta de comandos

Comandos:

- Engadir proxecto
- Escanear raíces
- Actualizar
- Amosar/agochar arquivados
- Abrir Axustes
- Copiar ruta do seleccionado
- Lanzar con cada acción
- Arquivar/desarquivar

Búsqueda fuzzy sobre etiquetas e alias.

### 11.7. Estados

- **Primeiro arranque:** benvida con “Engadir carpeta”, “Escanear `~/opt/git`” e “Importar”.
- **Baleiro:** ilustración simple e dúas accións.
- **Cargando:** filas skeleton; nunca un spinner de pantalla completa.
- **Escaneando:** barra de progreso na barra de estado, con cancelar.
- **Erro:** toast con mensaxe e, se aplica, botón “Abrir Axustes”.
- **Missing:** fila marcada; accións desactivadas agás “Borrar metadatos” e “Copiar ruta”.

### 11.8. Estilo

- Tokens CSS: `--bg`, `--surface`, `--surface-2`, `--border`, `--text`, `--muted`, `--accent`, `--danger`, `--warning`, `--success`.
- Tema claro/escuro automático con `prefers-color-scheme`; opción manual
  `system`, `light` ou `dark` que se aplica con `data-theme` en `<html>`.
- Azul de acento por defecto inspirado en Breeze (`#3daee9`), configurable.
- Tipografía do sistema (`system-ui`, `Noto Sans`), 13-14 px.
- Animacións de 120 ms; respectar `prefers-reduced-motion`.
- Contraste AA e foco visible.

### 11.9. Accesibilidade

- Toda acción ten equivalente de teclado.
- Filas cun rol accesible e etiquetas para os puntos de estado.
- Tooltips con atallos.
- Non depender só da cor: os estados levan texto/icona.

### 11.10. Axustes, idioma, tema, accións e pestanas

O botón ⚙ da barra superior, despois das accións, abre **Axustes** a tamaño
completo da aplicación. A vista ten navegación lateral por seccións (**Xeral**,
**Accións** e **Catálogo**) e só o contido da sección activa fai scroll.
Tamén se abre con `Ctrl+,`; `Esc`, a frecha de volver ou o botón «Cancelar»
péchano sen gardar.

**Xeral**

- Selector de idioma: `gl`, `en` ou `system`.
- Por defecto `gl`. A opción `system` usa `navigator.language`: se é galego ou
  inglés aplícao; noutro caso volve a galego.
- O cambio aplícase ao gardar, sen reiniciar, e actualiza
  `document.documentElement.lang`.
- Selector de tema: `system`, `light` ou `dark`. Por defecto `system`.
- `data-theme="light|dark"` en `<html>`; coa opción `system` escóitase
  `prefers-color-scheme` e actualízase se cambia o tema do sistema.
- Tamén se aplica ao gardar, sen reiniciar.

**Accións**

- Lista de accións con checkbox de visibilidade global (`enabled`).
- Selector de atallo `1`-`9` por acción; os atallos son únicos.
- Acción por defecto global: **Automática** ou unha acción visible.
- No detalle do proxecto, o botón **Configurar** abre un modal para agochar
  accións só dese proxecto. Gárdase en `project_hidden_actions`.
- As accións agochadas globalmente non se poden reactivar por proxecto.
- Editor de accións: crear/editar/borrar propias, editar/restaurar integradas,
  tipo, `argv` un por liña, `requires`, modo de sesión e presets de Web remota,
  Web local, abrir aplicación e terminal.
- No detalle do proxecto, a sección **URLs** abre un xestor con presets
  `remote`/`local`, claves personalizadas, etiqueta e URL.
- As accións con `{url:clave}` quedan desactivadas se o proxecto non ten esa
  clave.
- **Packs por proxecto**:
  - lidos desde `~/.config/project-manager/action-packs/*.json`;
  - asociados por ruta canónica;
  - accións de só lectura con etiqueta do pack;
  - checkbox para activar/desactivar o pack;
  - botón **Recargar packs** con erros visibles.
- **Escaneo**:
  - lista de raíces con checkbox, ruta, profundidade `1..6` e botón para quitar;
  - botón **Engadir raíz** co selector de carpetas;
  - por defecto só se sementa `~/opt/git` unha vez (`scan_roots_seeded`);
  - quitar unha raíz non borra os proxectos xa engadidos.

**Pestanas fixas**

- Lista ordenable con checkbox de visibilidade.
- «Todos» sempre visible, sempre a primeira e non reordenable.
- As frechas ↑/↓ cambian a orde relativa.
- As pestanas agochadas seguen na configuración para poder reactivalas.

**Pestanas personalizadas**

- Fórmula: `{ id, label, tags[], match: "any" | "all" }`.
- `id` é estable e xerado pola UI (`custom:<uuid>`).
- `label` é único (comparación sen distinguir maiúsculas).
- Debe ter polo menos unha tag.
- As tags compáranse normalizadas (sen diacríticos e sen distinguir
  maiúsculas), pero gárdase a grafía orixinal.
- As pestanas personalizadas engádense despois das fixas e tamén se poden
  reordenar.
- Se unha tag deixa de existir, a pestana queda baleira; non é un erro.

**Traducións**

- Todos os textos estáticos da UI viven en `src/lib/i18n/gl.ts` e
  `src/lib/i18n/en.ts`, cun conxunto de claves tipado.
- Soportan interpolación (`{name}`, `{count}`…) e plurais mediante
  `Intl.PluralRules`.
- As datas relativas, contadores e etiquetas de tecnoloxía/táboas tamén se
  localizan.
- As etiquetas das pestanas personalizadas son texto libre e non se traducen.
- Fase 2 pendente: localizar as mensaxes de erro estruturadas do backend Rust.

**Persistencia**

```text
ui.locale       gl | en | system
ui.theme        system | light | dark
ui.tabs.hidden  JSON array de ids fixos agochados
ui.tabs.order   JSON array coa orde dos ids fixos
ui.tabs.custom  JSON array de pestanas personalizadas
```

Os valores ausentes, corruptos ou con ids descoñecidos normalízanse aos
valores por defecto sen romper a UI. Non require migración de BD: as claves
créanse ao gardar a primeira vez.

---

## 12. Contrato Tauri

### 12.1. Comandos

| Comando | Entrada | Saída |
|---|---|---|
| `list_projects` | `ProjectFilter` | `ProjectView[]` |
| `get_project` | `id` | `ProjectView` |
| `add_project` | `path: String` | `ProjectView` |
| `update_project` | `UpdateProjectInput` | `ProjectView` |
| `archive_project` | `id, archived: bool` | `ProjectView` |
| `delete_project` | `id` | `()` |
| `set_project_tags` | `id, tags: String[]` | `ProjectView` |
| `set_project_urls` | `project_id, urls: ProjectUrlInput[]` | `ProjectView` |
| `set_project_hidden_actions` | `project_id, hidden: String[]` | `ProjectView` |
| `list_actions` | `()` | `ActionView[]` |
| `update_action_settings` | `actions: ActionSettingsInput[]` | `ActionView[]` |
| `upsert_action` | `ActionInput` | `ActionView[]` |
| `delete_action` | `slug` | `ActionView[]` |
| `reset_action` | `slug` | `ActionView[]` |
| `reload_project_action_packs` | `()` | `String[]` |
| `set_project_action_pack_enabled` | `pack_id, enabled` | `ProjectView` |
| `launch_project` | `id, action_slug` | `LaunchResult` |
| `scan_roots` | `roots?: String[], max_depth?: usize` | `ScanSummary` |
| `list_scan_roots` | `()` | `ScanRootView[]` |
| `set_scan_roots` | `roots: ScanRootInput[]` | `ScanRootView[]` |
| `refresh_projects` | `()` | `ProjectView[]` |
| `cancel_scan` | `()` | `()` |
| `get_settings` | `()` | `SettingsView` |
| `update_settings` | `SettingsPatch` | `SettingsView` |
| `detect_environment` | `()` | `EnvironmentInfo` |
| `export_data` | `path` | `ExportSummary` |
| `import_data` | `path, dry_run: bool` | `ImportSummary` |

`ProjectView` inclúe:

```ts
type ProjectView = {
  id: number;
  path: string;
  displayPath: string;     // con ~ se está baixo HOME
  name: string;
  kind: "git" | "git-bare" | "folder";
  tech: string | null;
  remoteUrl: string | null;
  favorite: boolean;
  archived: boolean;
  notes: string;
  tags: string[];
  urls: ProjectUrl[];
  defaultActionSlug: string | null;
  exists: boolean;
  lastOpenedAt: string | null;
  openCount: number;
  git: GitSummary | null;
  actions: ActionAvailability[];
  packs: ProjectActionPack[];
};
```

`ActionAvailability`:

```ts
type ActionAvailability = {
  slug: string;
  label: string;
  enabled: boolean;
  visible: boolean;
  requiredUrlKeys: string[];
  source: "builtin" | "custom" | "project-pack";
  projectId: number | null;
  packId: string | null;
  packName: string | null;
  reason?: string;         // "Non se atopou o binario opencode"
  shortcut?: string;       // "4"
};

type ProjectActionPack = {
  id: string;
  name: string;
  version: string | null;
  path: string;
  enabled: boolean;
  error: string | null;
  actionCount: number;
};

type ProjectUrl = {
  key: string;
  label: string;
  url: string;
};

type ActionInput = {
  slug: string | null;
  label: string;
  kind: "direct" | "terminal";
  argv: string[];
  requires: string[];
  sessionMode: "none" | "latest_session";
};

type ActionSettingsInput = {
  slug: string;
  enabled: boolean;
  shortcut: string | null;
};
```

### 12.2. Eventos

| Evento | Carga |
|---|---|
| `scan://progress` | `{ scanned, found, current }` |
| `scan://finished` | `{ found, updated, skipped, errors }` |
| `project://changed` | `{ id }` |
| `project://added` | `{ id }` |
| `launch://failed` | `{ projectId, actionSlug, message }` |
| `settings://changed` | `{}` |

### 12.3. Erros

```ts
type AppError = {
  code: string;
  message: string;   // en galego, para o usuario
  details?: string;  // para logs
};
```

Códigos:

```text
PROJECT_NOT_FOUND
PATH_NOT_FOUND
PATH_NOT_DIRECTORY
PATH_NOT_UTF8
DUPLICATE_PATH
ACTION_NOT_FOUND
COMMAND_NOT_FOUND
SPAWN_FAILED
SCAN_CANCELLED
DB_ERROR
IMPORT_INVALID
EXPORT_FAILED
```

### 12.4. Tipos xerados

Usar `tauri-specta` para xerar `src/lib/bindings.ts` desde Rust. En CI, comprobar que o ficheiro xerado está actualizado. Se isto complica demasiado o arranque, pódese comezar con tipos manuais e introducir `tauri-specta` na fase 2; o contrato é o mesmo.

---

## 13. Configuración e rutas

| Que | Ruta |
|---|---|
| BD | `${XDG_DATA_HOME:-~/.local/share}/project-manager/projects.db` |
| Configuración avanzada | `${XDG_CONFIG_HOME:-~/.config}/project-manager/config.toml` |
| Logs | `${XDG_STATE_HOME:-~/.local/state}/project-manager/` |
| Backup de BD | `.../project-manager/backups/projects-YYYYMMDD-HHMMSS.db` |
| Exportación | A elixida polo usuario (JSON) |

`config.toml` só para arranque e diagnóstico:

```toml
[general]
log_level = "info"       # error | warn | info | debug | trace

[database]
path = ""                # baleiro = ruta XDG por defecto

[ui]
theme = "system"         # system | light | dark
```

As configuracións normais (terminal, accións, orde, idioma, tema, pestanas do catálogo, etc.) viven na BD e edítanse na UI. Isto evita dúas fontes de verdade.

---

## 14. Seguridade

- As accións son `argv` arrays. **Non se executa un shell** agás que unha acción custom o declare explicitamente (`shell: true`, fóra do MVP).
- Os placeholders substitúense por elementos, non por concatenación de strings.
- Validar placeholders ao gardar accións; as URLs de proxecto rexeitan
  esquemas perigosos (`javascript`, `data`, `vbscript`).
- As accións propias poden executar binarios locais; só se cargan desde a BD
  local, nunca automaticamente desde directorios de proxectos.
- Os packs de accións só se len desde
  `~/.config/project-manager/action-packs/`; nunca desde un proxecto.
  Son declarativos, de só lectura e non poden conter código.
- Validar que `cwd` existe e é directorio antes de lanzar.
- Non se usa o plugin `shell` de Tauri.
- Capabilities mínimas:
  - `core:default`
  - `dialog:allow-open`
  - `dialog:allow-save` (exportación)
- CSP estrita; non se carga contido remoto.
- Non se segue symlinks no escaneo por defecto.
- Nunca se borran ficheiros do usuario.
- Os logs non inclúen variables de entorno completas nin tokens.
- O remote URL gárdase como texto; non se fan peticións de rede.

---

## 15. Rendemento

Obxectivos:

- Arranque en frío < 1 s nun equipo normal.
- Lista de 500 proxectos fluída; virtualizar a partir de 500.
- Busca < 50 ms con 1.000 proxectos.
- Escaneo de 1.000 directorios < 2 s (sen probes Git).
- Probe Git de 30 repos < 1,5 s con concorrencia 6.
- BD < 5 MB con 1.000 proxectos e historial podado.

Medidas:

- Carga inicial: ler proxectos e settings; despois probe Git en background.
- Non bloquear o comando `list_projects` con probes Git.
- Cache Git con TTL (`probe_ttl_secs`, por defecto 300 s).
- Refresco manual e ao arrancar. Opcional: ao enfocar a ventá, se pasaron > 60 s, cun límite.
- Pool de conexións SQLite e `spawn_blocking` para consultas.
- Virtualización da lista cando faga falta.

---

## 16. Erros e casos límite

| Caso | Comportamento |
|---|---|
| Ruta con espazos/unicode | Soportada; `argv` e `cwd` non se concatenan |
| Ruta non UTF-8 | Rexeitada con `PATH_NOT_UTF8` |
| Symlink a carpeta | Canonicalízase; dedupe por ruta real |
| Symlink roto | Ignórase no escaneo |
| Repo bare | `kind = git-bare`; só terminal; aviso na UI |
| Worktree | Trátase como proxecto; gárdase `git_common_dir` |
| Repo sen commits | Sen último commit; non é erro |
| Detached HEAD | Rama `HEAD (detached)` |
| Submodule | Non se escanea automaticamente; pódese engadir a man |
| Repo aniñado | Non se baixa no proxecto atopado; engádese a man |
| Permiso denegado | Lógrase e cóntase; o escaneo continúa |
| Proxecto movido | `exists = false`; accións desactivadas |
| Binario `code` ausente | Acción VS Code desactivada con motivo |
| `opencode` ausente | Acción OpenCode desactivada con motivo |
| Terminal ausente | Acción Terminal desactivada |
| DB bloqueada | `busy_timeout` 5 s; instancia única reduce o risco |
| DB corrupta | Backup previo, erro claro e opción de exportar/recrear |
| Acción con placeholder descoñecido | Erro ao gardar a acción |
| Acción con `{branch}` baleiro | Substitúese por cadea baleira; lógrase o argv final |
| Importación con duplicados | Fusiona por `path`; informa no resumo |
| Importación inválida | `IMPORT_INVALID`, non modifica nada |

---

## 17. Fases de implementación

### Fase 0 — Scaffold

- Crear Tauri 2 + Svelte 5 + Vite + TS.
- Configurar `tauri.conf.json`, capabilities, iconas, `.gitignore`.
- Engadir migracións e pool SQLite.
- `cargo fmt`, `clippy`, `pnpm check` en CI.

**Aceptación:** `pnpm tauri dev` abre unha ventá baleira; `cargo test` pasa; a BD créase co esquema.

### Fase 1 — Catálogo

- Modelos, repositorios e migración.
- `add_project`, `list_projects`, `update_project`, `archive_project`, `delete_project`.
- Tags, notas, favoritos, acción por defecto.
- Raíces de escaneo, scanner con marcadores, detección de tecnoloxía.
- Probe Git básico (rama, dirty, remote, último commit).

**Aceptación:** engádese unha carpeta a man; escanéase `~/opt/git` e atópanse os repos; os campos de usuario sobreviven a reescaneos; os missing detéctanse.

### Fase 2 — Lanzador

- Seed de accións.
- Detección de terminal e de binarios co `PATH` de login.
- Adaptadores de terminal.
- `launch_project`, spawn desacoplado, reaper, logs, eventos de lanzamento.
- Accións desactivadas cando falta un binario.

**Aceptación:** as catro accións abren no `cwd` correcto; OpenCode arrinca dentro do terminal; se falta `opencode`, a acción está desactivada e explícase.

### Fase 3 — UI

- Layout, lista, barra lateral, detalle, busca, filtros, paleta.
- Diálogos de engadir, escanear, axustes.
- Tags, notas con autosave, favoritos, arquivado.
- Estados baleiros, loading, toasts, teclado.

**Aceptación:** pódese xestionar todo o catálogo sen tocar a BD; a navegación por teclado cobre o fluxo principal; a UI responde < 100 ms con 200 proxectos.

### Fase 4 — Integración e empaquetado

- `.desktop`, icona, AppImage e `.deb`.
- Instancia única, `--add`, `--show`, `--scan`.
- Menú de Dolphin (script de instalación).
- Documentación de atallo global.
- Backup antes de migracións.

**Aceptación:** AppImage arrinca en KDE Wayland e X11; o menú de Dolphin engade unha carpeta á instancia aberta; o `.desktop` aparece no menú de aplicacións.

### Fase 5 — Pulido

- Export/import JSON con dry-run.
- Drag & drop de carpetas.
- Mellora de missing (copiar ruta, borrar metadatos).
- Virtualización se fai falta.
- Accesibilidade e revisión de contrastes.
- README con capturas e troubleshooting.

**Aceptación:** export/import round-trip; drag & drop funciona; non hai regresións de teclado.

O MVP considérase completo ao rematar a Fase 4. A Fase 5 pode ir en paralelo.

---

## 18. Probas

### 18.1. Fixtures

```text
tests/fixtures/
├── python-app/          pyproject.toml + git init
├── rust-app/            Cargo.toml + git init
├── plain-folder/        sen marcadores
├── bare-repo.git/       git init --bare
├── worktree/            git worktree add
├── nested/
│   └── node_modules/foo/package.json   # non debe aparecer
└── ruta con espacios/ñandú/            # ruta unicode
```

### 18.2. Rust

- Unitarios:
  - normalización de busca;
  - substitución de placeholders;
  - regras de escaneo e skips;
  - construción de argv por emulador;
  - parsing de `status --porcelain=v2 -z`;
  - validación de importación.
- Integración:
  - migracións desde cero e desde v1;
  - add/list/update/archive/delete;
  - escaneo de fixtures;
  - probe Git con repos temporais;
  - lanzamento cun binario fake (`sh -c`? non: un script executable temporal) para comprobar `cwd` e argv;
  - export/import round-trip.

### 18.3. Frontend

- Vitest para formatos de ruta, contadores e parser de filtros (se parte está en TS).
- Test de compoñentes para estados baleiros, filas e teclado.
- Smoke manual en KDE Wayland e X11.

### 18.4. Matriz manual

| Escenario | Wayland | X11 |
|---|---|---|
| Konsole | si | si |
| Alacritty/Kitty | si | si |
| VS Code presente | si | si |
| `code` ausente | si | si |
| OpenCode presente/ausente | si | si |
| Ruta con espazos/unicode | si | si |
| Proxecto missing | si | si |
| AppImage en sistema limpo | si | — |

---

## 19. Empaquetado e instalación

```bash
pnpm install
pnpm tauri dev
pnpm tauri build
```

Artefactos:

```text
src-tauri/target/release/bundle/appimage/Project Manager_<version>_amd64.AppImage
src-tauri/target/release/bundle/deb/project-manager_<version>_amd64.deb
```

### 19.1. Versionado

- Fonte de verdade para o empaquetado: `src-tauri/tauri.conf.json`.
- Versión da CLI: `src-tauri/Cargo.toml` (`CARGO_PKG_VERSION`).
- Versión de frontend/tooling: `package.json`.
- SemVer (`MAJOR.MINOR.PATCH`) e tag Git `vX.Y.Z`.
- `scripts/set-version.sh <version>` actualiza os tres manifestos e os nomes de
  paquete dos READMEs.
- `Cargo.lock` actualízase ao compilar.
- A UI le a versión con `getVersion()` e amósaa en Axustes → Xeral e na barra
  de estado.
- `project-manager --version` imprime a versión da CLI.

`tauri.conf.json` (resumo):

```json
{
  "productName": "Project Manager",
  "identifier": "io.github.hlfernandez.projectmanager",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../build"
  },
  "app": {
    "windows": [
      {
        "title": "Project Manager",
        "width": 1100,
        "height": 720,
        "minWidth": 800,
        "minHeight": 520,
        "resizable": true,
        "center": true,
        "decorations": true,
        "dragDropEnabled": true
      }
    ],
    "security": {
      "csp": "default-src 'self'; img-src 'self' asset: data:; style-src 'self' 'unsafe-inline'; script-src 'self'"
    }
  },
  "bundle": {
    "active": true,
    "targets": ["appimage", "deb"],
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.icns", "icons/icon.ico"],
    "category": "DeveloperTool",
    "shortDescription": "Xestor e lanzador de proxectos",
    "longDescription": "Cataloga proxectos Git e non Git e ábreos en VS Code, Dolphin, terminal ou terminal con OpenCode."
  }
}
```

Integración KDE:

```bash
scripts/install-kde-integration.sh
```

Copia:

- `packaging/project-manager.desktop` → `~/.local/share/applications/`
- `packaging/project-manager-servicemenu.desktop` → `~/.local/share/kio/servicemenus/`
- `packaging/project-manager.svg` → `~/.local/share/icons/hicolor/scalable/apps/`
- Actualiza cachés con `kbuildsycoca6` e `gtk-update-icon-cache` se existen.

---

## 20. Exportación / importación

Formato JSON:

```json
{
  "format": "project-manager",
  "version": 1,
  "exportedAt": "2026-12-02T10:00:00Z",
  "projects": [
    {
      "path": "/home/usuario/opt/git/rexistro",
      "name": "rexistro",
      "kind": "git",
      "tech": "python",
      "remoteUrl": "git@github.com:hlfernandez/registro-comidas.git",
      "favorite": true,
      "archived": false,
      "notes": "App de comidas",
      "tags": ["python", "comida"],
      "defaultActionSlug": "opencode"
    }
  ],
  "actions": [],
  "settings": {}
}
```

- `export_data` non exporta eventos de lanzamento por defecto.
- `import_data(dry_run = true)` devolve que se creará, actualizará e ignorará.
- A importación fusiona por `path` canonicalizado; non borra proxectos existentes.
- Antes de importar, faise backup da BD.

---

## 21. Futuro (fóra do MVP)

- Panel Git máis completo: staged/unstaged/untracked, ahead/behind, último commit, botón para `lazygit` ou `code --diff`.
- Integración OpenCode vía `opencode serve` + SDK: listar sesións, retomar, ver worktrees.
- Workspaces: abrir varios proxectos á vez con accións combinadas.
- Detección de proxectos movidos por remote.
- Operacións en lote: probe, fetch, arquivar.
- Tray icon e KRunner plugin.
- Sincronización de metadatos vía exportación nun repo de dotfiles.
- FTS5 se o catálogo medra moito.
- Soporte de Windows/macOS.
- Auto-update.

---

## Apéndice A — Exemplos de accións custom

```json
{
  "slug": "lazygit",
  "label": "lazygit",
  "kind": "terminal",
  "argv": ["lazygit", "-p", "{path}"],
  "requires": ["lazygit"]
}
```

```json
{
  "slug": "vscode-reuse",
  "label": "VS Code (mesma ventá)",
  "kind": "direct",
  "argv": ["code", "{path}"],
  "requires": ["code"]
}
```

```json
{
  "slug": "shell",
  "label": "Shell",
  "kind": "terminal",
  "argv": [],
  "requires": []
}
```

```json
{
  "slug": "web-remote",
  "label": "Web remota",
  "kind": "direct",
  "argv": ["xdg-open", "{url:remote}"],
  "requires": ["xdg-open"]
}
```

```json
{
  "slug": "obsidian",
  "label": "Obsidian",
  "kind": "direct",
  "argv": ["obsidian", "obsidian://open?vault={name}"],
  "requires": ["obsidian"]
}
```

---

## Apéndice B — Resumo de atallos

```text
Ctrl+K       paleta
Ctrl+F / /   buscar
Ctrl+N       engadir
Ctrl+R       actualizar
Enter        acción por defecto
1..9         Accións cos atallos configurados
Ctrl+Enter   menú de accións
Space        detalle
F2           renomear
Delete       arquivar
Ctrl+Shift+A arquivados
Esc          limpar/pechar
```

---

## Apéndice C — Glosario

- **Proxecto:** carpeta catalogada, con ou sen Git.
- **Missing:** proxecto cuxa ruta xa non existe.
- **Probe:** lectura do estado Git e do filesystem para actualizar a caché.
- **Acción:** plantilla de lanzamento (`direct` ou `terminal`).
- **Raíz de escaneo:** carpeta baixo a cal se buscan proxectos.
- **Worktree:** working tree adicional dun repo Git; trátase como proxecto.
