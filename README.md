# Project Manager and Launcher

**Galego** · [English](README.en.md)

Xestor e lanzador local de proxectos para Linux/KDE.

A aplicación cataloga carpetas Git e non Git, garda metadatos (tags, notas,
favoritos, arquivado) e ábreas en:

- VS Code
- Dolphin
- Terminal na carpeta do proxecto
- OpenCode na carpeta do proxecto (retoma a última sesión se existe)

O deseño completo está en [SPEC.md](./SPEC.md).

## Captura

![Project Manager en galego: catálogo, panel de detalle e pestanas configurables](docs/screenshot-gl.png)

## Estado actual

Scaffold funcional de Tauri 2 + Svelte 5 + SQLite:

- Catálogo con SQLite en `~/.local/share/project-manager/projects.db`.
- Migracións e seed das catro accións.
- Engadir, listar, buscar, filtrar, tags, notas, favoritos e arquivar.
- Pestanas do catálogo configurables: visibilidade e orde das fixas, e pestanas
  personalizadas por tags con coincidencia «calquera» ou «todas».
- Interface multilingüe: galego, inglés e idioma do sistema, configurable en
  Axustes → Xeral.
- Temas claro, escuro e sistema, configurable en Axustes → Xeral.
- Accións configurables: visibilidade global, atallos `1..9`, acción por
  defecto, accións propias e visibilidade específica por proxecto.
- Varias URLs por proxecto (`remote`, `local` e claves personalizadas)
  inxectables nas accións mediante placeholders.
- Packs de accións por proxecto definidos en JSON, de só lectura e activables
  desde o proxecto.
- Escaneo de repos Git e carpetas con marcadores de tecnoloxía.
- Probe Git: rama, dirty, ahead/behind e último commit.
- Lanzador con `argv` arrays, detección de terminal e `PATH` do shell de login.
- OpenCode retoma automaticamente a última sesión do directorio, se existe.
- UI Svelte con barra lateral, lista, detalle e atallos de teclado.
- Menú contextual propio nas filas de proxecto; o menú nativo do WebView está
  suprimido.
- Empaquetado `.deb`, build con Docker e instalación local.

O fluxo recomendado é **compilar en Docker** e **executar no host**. Así a app
usa o VS Code, Dolphin, Konsole e OpenCode do sistema.

## Axustes, idioma e tema

O botón ⚙ da barra superior (ou `Ctrl+,`) abre **Axustes** a tamaño completo
da aplicación, cunha navegación lateral por seccións:

- **Xeral**:
  - Idioma **Galego**, **English** ou **Sistema**. Por defecto emprégase o
    galego. Coa opción Sistema segue o idioma do sistema cando é galego ou
    inglés; noutro caso queda en galego.
  - Tema **Sistema**, **Claro** ou **Escuro**. Por defecto segue o tema do
    sistema.
- **Catálogo**:
  - Amosar/agochar e reordenar as pestanas fixas: Todos, Favoritos, Recientes,
    Git, Carpetas, Con cambios, Missing e Arquivados. «Todos» está sempre
    dispoñible.
  - Crear pestanas personalizadas a partir das tags dos proxectos, escollendo se
    abonda con «calquera» das tags ou se deben estar «todas».

A configuración gárdase na BD local baixo as claves `ui.locale`, `ui.theme`,
`ui.tabs.hidden`, `ui.tabs.order` e `ui.tabs.custom`.

## Accións

En **Axustes → Accións** pódese:

- Amosar ou agochar cada acción globalmente.
- Asignar un atallo do `1` ao `9`.
- Escoller a acción por defecto global (**Automática** ou unha acción concreta).
- Crear, editar e borrar **accións propias**.
- Editar as accións integradas e **restaurar** a súa definición orixinal.

O editor de accións permite:

- Tipo **directa** ou **terminal**.
- Argumentos, un por liña.
- Binarios requiridos.
- Modo de sesión.
- Presets para **Web remota**, **Web local**, **Abrir aplicación** e
  **Comando no terminal**.

Placeholders dispoñibles:

```text
{path} {name} {branch} {remote} {id}
{url:remote} {url:local} {url:<clave>}
```

No panel de detalle de cada proxecto, o botón **Configurar** da sección
**Accións** permite agochar accións só para ese proxecto.

A acción por defecto resólvese así:

1. A acción por defecto do proxecto, se está visible e dispoñible.
2. A acción por defecto global, se está visible e dispoñible.
3. A primeira acción visible e dispoñible.

As accións agochadas globalmente non se poden reactivar desde un proxecto.

## URLs do proxecto

Cada proxecto pode ter varias URLs identificadas por unha clave. Inicialmente
ofrécense **Remota** (`remote`) e **Local** (`local`), e pódense engadir claves
personalizadas como `docs` ou `demo`.

- As URLs edítanse desde a sección **URLs** do panel de detalle.
- As accións poden usar `{url:remote}`, `{url:local}` ou `{url:docs}`.
- Se unha acción require unha URL que o proxecto non ten, aparece desactivada
  cun motivo claro.

Exemplo de acción propia para abrir a web remota:

```text
xdg-open
{url:remote}
```

Outro exemplo, para abrir unha bóveda de Obsidian:

```text
obsidian
obsidian://open?vault={name}
```

## Packs de accións por proxecto

Ademais das accións globais creadas en Axustes, un proxecto pode ter accións
propias definidas nun pack JSON:

```text
~/.config/project-manager/action-packs/sing-web.json
```

```json
{
  "schemaVersion": 1,
  "id": "sing-web-actions",
  "name": "Accións de Sing Web",
  "version": "1.0.0",
  "projectPath": "/home/hlfernandez/Investigacion/SING/Web/sing-web",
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

- O pack asóciase ao proxecto pola **ruta canónica** (`projectPath`), non polo
  nome do ficheiro.
- As accións do pack só aparecen nese proxecto.
- Son de **só lectura**: edítanse no JSON, non na UI.
- Desde o diálogo de accións do proxecto pódese activar/desactivar o pack e
  recargar os packs.
- O ficheiro pode ter unha ou varias accións.
- As accións globais seguen creándose e editándose en **Axustes → Accións**.

Se o pack ten un JSON inválido ou apunta a unha ruta inexistente, amósase o
erro e non se aplican cambios destrutivos.

O contrato formal está en
[`docs/action-pack.schema.json`](./docs/action-pack.schema.json).

## Raíces de escaneo

En **Axustes → Escaneo** pódense configurar as carpetas que se percorren ao
premer **Escanear**:

- activar ou desactivar cada raíz;
- escoller a profundidade máxima (`1..6`);
- engadir carpetas co selector de directorios;
- quitar raíces.

No primeiro arranque engádese automaticamente `~/opt/git` se existe. Quitar
unha raíz non borra os proxectos xa engadidos.

## Versión

A versión aparece en **Axustes → Xeral** e na barra de estado. Desde terminal:

```bash
project-manager --version
```

Para actualizar todas as fontes de versión:

```bash
./scripts/set-version.sh 1.2.0
git tag -a v1.2.0 -m "v1.2.0"
```

## Requisitos

- Ubuntu/Kubuntu 24.04 con KDE Plasma (Wayland ou X11).
- Docker para a build recomendada.
- `code`, `dolphin`, un terminal e `opencode` para as accións correspondentes.

O runtime de GTK/WebKit xa vén no sistema ou o instala `apt` co `.deb`:

```text
libwebkit2gtk-4.1-0
libgtk-3-0t64
libsoup-3.0-0
libjavascriptcoregtk-4.1-0
```

## Build con Docker (recomendado)

Non instala dependencias de compilación no host. A imaxe inclúe Ubuntu 24.04,
Rust, Node, pnpm, GTK/WebKit `-dev` e as ferramentas de Tauri.

```bash
./scripts/build-docker.sh
```

A primeira vez constrúe a imaxe e pode tardar uns minutos. Despois reutiliza a
caché. O resultado é:

```text
src-tauri/target/release/bundle/deb/*.deb
```

O nome actual do paquete é `Project Manager_1.3.0_amd64.deb`.

O script tamén copia os artefactos a `dist/`:

```text
dist/project-manager
dist/Project Manager_1.3.0_amd64.deb
```

O `dist/` está ignorado por git; é para uso local.

O script comproba que o binario non teña `RPATH`/`RUNPATH` cara a
`/workspace`, `/home/dev` ou unha contorna conda.

Para saltar os tests nunha build rápida:

```bash
SKIP_TESTS=1 ./scripts/build-docker.sh
```

## Build nativa (alternativa)

Só se non queres usar Docker. Neste caso necesitas `sudo apt` para os headers e
unha contorna conda para Rust/Node/pnpm.

```bash
conda env create -f environment.yml
conda activate project-manager-tools

sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
  libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
  librsvg2-dev libayatana-appindicator3-dev libxdo-dev \
  build-essential pkg-config patchelf

./scripts/check-env.sh
./scripts/build.sh
```

`environment.yml` só fornece Rust, Node e pnpm. GTK/WebKit veñen de apt para
que o binario use as mesmas librarías que o sistema.

## Como lanzar a aplicación

### 1. Instalación local sen `sudo` (recomendada)

```bash
./scripts/install-local.sh
project-manager
```

Usa o binario de `src-tauri/target/release/` se existe; se non, de `dist/`.

Isto instala:

```text
~/.local/bin/project-manager
~/.local/share/applications/project-manager.desktop
~/.local/share/kio/servicemenus/project-manager-servicemenu.desktop
~/.local/share/icons/hicolor/scalable/apps/project-manager.svg
```

O instalador pecha automaticamente calquera instancia anterior de Project
Manager para que a próxima apertura use o binario novo.

Ao lanzar **OpenCode**, a app mostra un aviso indicando se continúa a sesión
máis recente ou se abre unha nova.

Tamén aparece **Project Manager** no menú de KDE. Se `~/.local/bin` non está no
`PATH`, usa:

```bash
~/.local/bin/project-manager
```

Desinstalar:

```bash
./scripts/uninstall-local.sh
```

### 2. Instalación como paquete `.deb`

```bash
./scripts/install-deb.sh
project-manager
```

Equivale a:

```bash
sudo apt install ./dist/*.deb
```

Isto instala en `/usr` e crea a entrada de menú do sistema. Require `sudo`.

Se antes instalaches a versión local, executa `./scripts/uninstall-local.sh`
para que a entrada local non eclipse a do paquete.

### 3. Directamente desde o repositorio

```bash
./scripts/run-local.sh
```

Versión debug, se existe:

```bash
./scripts/run-local.sh --debug
```

## Integración con Dolphin

Os instaladores xeran o service menu “Engadir a Project Manager” con ruta
absoluta ao binario. Tamén se pode executar manualmente:

```bash
./scripts/install-kde-integration.sh
```

Este script detecta `project-manager` en `~/.local/bin` ou no `PATH`, instala
as iconas PNG en 32/128/256/512 px (ademais do SVG) e xera o `.desktop` cunha
ruta absoluta á icona de 256 px. Isto evita depender da caché de iconas de KDE.

Se o menú non se actualiza inmediatamente, pecha e abre sesión en KDE. Como
último recurso:

```bash
rm -f ~/.cache/icon-cache.kcache
kbuildsycoca5 --noincremental
```


## Probas manuais recomendadas

- Engadir unha carpeta e escanear `~/opt/git`.
- Abrir con VS Code, Dolphin, Terminal e OpenCode.
- OpenCode continúa automaticamente a sesión máis recente do proxecto se
  existe; se non hai ningunha, abre unha sesión nova.
- Verificar que o directorio de traballo é o do proxecto.
- Tags, notas, favorito, arquivar e borrar metadatos.
- Borrar metadatos **non** debe borrar ficheiros.
- Proxecto cuxa ruta xa non existe.
- Repo Git dirty e worktree.
- Ruta con espazos e caracteres unicode.
- `code`/`opencode` ausentes: a acción debe aparecer desactivada.
- Lanzar desde o menú de KDE, non só desde a terminal.
- `project-manager --add <ruta>` cunha instancia xa aberta.

## Troubleshooting

- **Docker non arrinca:** comproba `docker info` e que o usuario está no grupo
  `docker`.
- **`TooManyOpenFiles`/inotify durante a build:** Tauri crea un watcher mesmo
  en `build`. O script executa dentro do contedor como root para non compartir
  o límite de inotify do teu UID e despois devolve a propiedade dos ficheiros.
  Se persistise, aumenta `fs.inotify.max_user_instances` no host.
- **`pkg-config` non atopa GTK/WebKit na build nativa:** executa
  `./scripts/check-env.sh` e instala os paquetes `-dev` de apt.
- **Build con librarías de conda:** a contorna conda só debe ter Rust/Node/pnpm.
  Se fornece GTK/WebKit, o binario pode quedar ligado a `$CONDA_PREFIX`.
- **Comprobar dependencias do binario:**

  ```bash
  ldd src-tauri/target/release/project-manager
  readelf -d src-tauri/target/release/project-manager | grep -E 'RPATH|RUNPATH'
  ```

  Non debería haber `RPATH`/`RUNPATH` cara a Docker ou conda.
- **`opencode` non aparece:** a app resolve comandos combinando o `PATH` do
  proceso, o do shell de login e directorios coñecidos como `~/.opencode/bin`,
  `~/.local/bin`, `~/.cargo/bin` e `~/.bun/bin`. Se aínda non aparece, comproba
  `command -v opencode` e reinicia a app.
- **VS Code non atopa `conda`:** a app pasa o seu `PATH` aumentado aos procesos
  que lanza, incluíndo Miniconda/Anaconda. Se VS Code xa estaba aberto, pecha
  todas as súas ventás e volve abrilo desde Project Manager; o proceso antigo
  conserva o entorno anterior.
- **OpenCode abre un terminal baleiro:** Konsole interpreta `--session` como
  opción propia despois de `-e`; a app usa `--continue`, que si chega ao
  comando.
- **Logs:** executar desde terminal con `RUST_LOG=debug`.

## Estrutura

```text
docker/              Dockerfile de build
environment.yml      Ferramentas de build nativa (Rust/Node/pnpm)
scripts/             build Docker, build nativa, run, install local/deb, KDE
dist/                Artefactos locais (ignorado por git)
docs/                Capturas para a documentación
src/                 UI Svelte 5
src-tauri/src/       backend Rust, SQLite e lanzador
src-tauri/migrations esquema SQLite
packaging/           templates .desktop, service menu e icona
```

## Notas

- A base de datos é un índice: borrar un proxecto da app non borra ficheiros.
- Non se executa un shell para lanzar accións; úsanse arrays de argumentos.
- O estado Git é cache; actualízase ao arrancar, ao escanear ou co botón de
  refresco.
- Conda e Docker son alternativas de build; non fan falta os dous.
- O obxectivo de distribución é `.deb`; AppImage queda fóra desta entrega.

## Autoría e licenza

- Autor: **Hugo López Fernández**.
- Licenza: [MIT](./LICENSE).
- Creado con **OpenCodeV2 + DeepSeek V4.1 Flash 1017**.
