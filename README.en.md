# Project Manager and Launcher

[Galego](README.md) · **English**

Local project manager and launcher for Linux/KDE.

The application catalogs Git and non-Git folders, stores metadata (tags, notes,
favorites, archived state) and opens them in:

- VS Code
- Dolphin
- Terminal in the project folder
- OpenCode in the project folder (resumes the latest session if it exists)

The complete design is in [SPEC.md](./SPEC.md).

## Screenshot

![Project Manager in English: catalog, detail panel and configurable tabs](docs/screenshot-en.png)

## Current status

Functional Tauri 2 + Svelte 5 + SQLite scaffold:

- Project catalog backed by SQLite at `~/.local/share/project-manager/projects.db`.
- Migrations and seed for the four actions.
- Add, list, search, filter, tags, notes, favorites and archive.
- Configurable catalog tabs: show/hide and reorder fixed tabs, plus custom tabs
  based on tags with “any” or “all” matching.
- Multilingual interface: Galician, English and system language, configurable
  in Settings → General.
- Light, dark and system themes, configurable in Settings → General.
- Configurable actions: global visibility, `1..9` shortcuts, default action,
  custom actions and per-project visibility.
- Multiple project URLs (`remote`, `local` and custom keys) injectable into
  actions through placeholders.
- Per-project JSON action packs, read-only and toggleable from the project.
- Scan Git repositories and folders using technology markers.
- Git probe: branch, dirty state, ahead/behind and last commit.
- Launcher using `argv` arrays, terminal detection and the login shell's `PATH`.
- OpenCode automatically resumes the latest session for the directory, if it
  exists.
- Svelte UI with sidebar, list, detail panel and keyboard shortcuts.
- Custom context menu on project rows; the WebView native context menu is
  suppressed.
- `.deb` packaging, Docker build and local installation.

The recommended flow is to **build in Docker** and **run on the host**. This way
the app uses the system's VS Code, Dolphin, Konsole and OpenCode.

## Settings, language and theme

The ⚙ button in the top toolbar (or `Ctrl+,`) opens **Settings** full-window,
with a side navigation for its sections:

- **General**:
  - Language **Galego**, **English** or **System**. Galician is used by
    default. With System, the app follows the system language when it is
    Galician or English; otherwise it falls back to Galician.
  - Theme **System**, **Light** or **Dark**. It follows the system theme by
    default.
- **Catalog**:
  - Show/hide and reorder the fixed tabs: All, Favorites, Recent, Git, Folders,
    Dirty, Missing and Archived. “All” is always available.
  - Create custom tabs from project tags, choosing whether “any” of the tags is
    enough or “all” of them must be present.

The settings are stored in the local database under the `ui.locale`, `ui.theme`,
`ui.tabs.hidden`, `ui.tabs.order` and `ui.tabs.custom` keys.

## Actions

In **Settings → Actions** you can:

- Show or hide each action globally.
- Assign a shortcut from `1` to `9`.
- Choose the global default action (**Automatic** or a specific action).
- Create, edit and delete **custom actions**.
- Edit built-in actions and **restore** their original definition.

The action editor supports:

- **Direct** or **terminal** kind.
- Arguments, one per line.
- Required binaries.
- Session mode.
- Presets for **Remote web**, **Local web**, **Open application** and
  **Terminal command**.

Available placeholders:

```text
{path} {name} {branch} {remote} {id}
{url:remote} {url:local} {url:<key>}
```

In each project's detail panel, the **Configure** button in the **Actions**
section lets you hide actions for that project only.

The default action is resolved as follows:

1. The project's default action, if it is visible and available.
2. The global default action, if it is visible and available.
3. The first visible and available action.

Actions hidden globally cannot be re-enabled from a project.

## Project URLs

Each project can have several URLs identified by a key. **Remote** (`remote`)
and **Local** (`local`) are offered initially, and custom keys such as `docs`
or `demo` can be added.

- URLs are edited from the **URLs** section of the detail panel.
- Actions can use `{url:remote}`, `{url:local}` or `{url:docs}`.
- If an action requires a URL the project does not have, it appears disabled
  with a clear reason.

Example custom action to open the remote website:

```text
xdg-open
{url:remote}
```

Another example, to open an Obsidian vault:

```text
obsidian
obsidian://open?vault={name}
```

## Per-project action packs

In addition to the global actions created in Settings, a project can have its
own actions defined in a JSON pack:

```text
~/.config/project-manager/action-packs/sing-web.json
```

```json
{
  "schemaVersion": 1,
  "id": "sing-web-actions",
  "name": "Sing Web actions",
  "version": "1.0.0",
  "projectPath": "/home/hlfernandez/Investigacion/SING/Web/sing-web",
  "actions": [
    {
      "slug": "web-remote",
      "label": "Remote web",
      "kind": "direct",
      "argv": ["xdg-open", "{url:remote}"],
      "requires": ["xdg-open"]
    }
  ]
}
```

- The pack is associated with the project by its **canonical path**
  (`projectPath`), not by the file name.
- Pack actions only appear in that project.
- They are **read-only**: edit the JSON, not the UI.
- The project actions dialog lets you enable/disable the pack and reload packs.
- A pack can contain one or more actions.
- Global actions are still created and edited in **Settings → Actions**.

If a pack has invalid JSON or points to a missing path, the error is shown and
no destructive changes are applied.

The formal contract is in
[`docs/action-pack.schema.json`](./docs/action-pack.schema.json).

## Scan roots

In **Settings → Scanning** you can configure the folders traversed when you
press **Scan**:

- enable or disable each root;
- choose the maximum depth (`1..6`);
- add folders with the directory picker;
- remove roots.

On first startup `~/opt/git` is added automatically if it exists. Removing a
root does not delete already added projects.

## Version

The version is shown in **Settings → General** and in the status bar. From a
terminal:

```bash
project-manager --version
```

To update all version sources:

```bash
./scripts/set-version.sh 1.2.0
git tag -a v1.2.0 -m "v1.2.0"
```

## Requirements

- Ubuntu/Kubuntu 24.04 with KDE Plasma (Wayland or X11).
- Docker for the recommended build.
- `code`, `dolphin`, a terminal and `opencode` for the corresponding actions.

The GTK/WebKit runtime is already provided by the system or installed via `apt`
with the `.deb`:

```text
libwebkit2gtk-4.1-0
libgtk-3-0t64
libsoup-3.0-0
libjavascriptcoregtk-4.1-0
```

## Docker build (recommended)

Does not install build dependencies on the host. The image includes Ubuntu
24.04, Rust, Node, pnpm, GTK/WebKit `-dev` and the Tauri tools.

```bash
./scripts/build-docker.sh
```

The first run builds the image and can take a few minutes. After that it reuses
the cache. The result is:

```text
src-tauri/target/release/bundle/deb/*.deb
```

The current package name is `Project Manager_1.3.0_amd64.deb`.

The script also copies the artifacts to `dist/`:

```text
dist/project-manager
dist/Project Manager_1.3.0_amd64.deb
```

`dist/` is ignored by git; it is for local use.

The script checks that the binary has no `RPATH`/`RUNPATH` pointing to
`/workspace`, `/home/dev` or a conda environment.

To skip tests in a quick build:

```bash
SKIP_TESTS=1 ./scripts/build-docker.sh
```

## Native build (alternative)

Only if you don't want to use Docker. In this case you need `sudo apt` for the
headers and a conda environment for Rust/Node/pnpm.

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

`environment.yml` only provides Rust, Node and pnpm. GTK/WebKit come from apt so
the binary uses the same libraries as the system.

## How to launch the application

### 1. Local installation without `sudo` (recommended)

```bash
./scripts/install-local.sh
project-manager
```

Uses the binary from `src-tauri/target/release/` if it exists; otherwise from
`dist/`.

This installs:

```text
~/.local/bin/project-manager
~/.local/share/applications/project-manager.desktop
~/.local/share/kio/servicemenus/project-manager-servicemenu.desktop
~/.local/share/icons/hicolor/scalable/apps/project-manager.svg
```

The installer automatically closes any previous Project Manager instance so the
next launch uses the new binary.

When launching **OpenCode**, the app shows a notice indicating whether it is
continuing the most recent session or opening a new one.

**Project Manager** also appears in the KDE menu. If `~/.local/bin` is not in
your `PATH`, use:

```bash
~/.local/bin/project-manager
```

Uninstall:

```bash
./scripts/uninstall-local.sh
```

### 2. `.deb` package installation

```bash
./scripts/install-deb.sh
project-manager
```

Equivalent to:

```bash
sudo apt install ./dist/*.deb
```

This installs to `/usr` and creates the system menu entry. Requires `sudo`.

If you previously installed the local version, run
`./scripts/uninstall-local.sh` so the local entry does not shadow the package
one.

### 3. Directly from the repository

```bash
./scripts/run-local.sh
```

Debug version, if it exists:

```bash
./scripts/run-local.sh --debug
```

## Dolphin integration

The installers generate the “Add to Project Manager” service menu with an
absolute path to the binary. It can also be run manually:

```bash
./scripts/install-kde-integration.sh
```

This script detects `project-manager` in `~/.local/bin` or in the `PATH`,
installs the PNG icons at 32/128/256/512 px (in addition to the SVG) and
generates the `.desktop` file with an absolute path to the 256 px icon. This
avoids depending on KDE's icon cache.

If the menu does not update immediately, log out and back in to KDE. As a last
resort:

```bash
rm -f ~/.cache/icon-cache.kcache
kbuildsycoca5 --noincremental
```


## Recommended manual tests

- Add a folder and scan `~/opt/git`.
- Open with VS Code, Dolphin, Terminal and OpenCode.
- OpenCode automatically continues the project's most recent session if one
  exists; if none exists, it opens a new session.
- Verify that the working directory is the project's.
- Tags, notes, favorite, archive and delete metadata.
- Deleting metadata **must not** delete files.
- Project whose path no longer exists.
- Dirty Git repo and worktree.
- Path with spaces and Unicode characters.
- Missing `code`/`opencode`: the action must appear disabled.
- Launch from the KDE menu, not only from the terminal.
- `project-manager --add <path>` with an already open instance.

## Troubleshooting

- **Docker won't start:** check `docker info` and that the user is in the
  `docker` group.
- **`TooManyOpenFiles`/inotify during the build:** Tauri creates a watcher even
  in `build`. The script runs inside the container as root so it doesn't share
  your UID's inotify limit and then restores file ownership. If it persists,
  increase `fs.inotify.max_user_instances` on the host.
- **`pkg-config` can't find GTK/WebKit in the native build:** run
  `./scripts/check-env.sh` and install the apt `-dev` packages.
- **Build with conda libraries:** the conda environment should only contain
  Rust/Node/pnpm. If it provides GTK/WebKit, the binary may end up linked to
  `$CONDA_PREFIX`.
- **Check the binary's dependencies:**

  ```bash
  ldd src-tauri/target/release/project-manager
  readelf -d src-tauri/target/release/project-manager | grep -E 'RPATH|RUNPATH'
  ```

  There should be no `RPATH`/`RUNPATH` pointing to Docker or conda.
- **`opencode` does not appear:** the app resolves commands by combining the
  process `PATH`, the login shell's `PATH` and known directories such as
  `~/.opencode/bin`, `~/.local/bin`, `~/.cargo/bin` and `~/.bun/bin`. If it still
  doesn't appear, check `command -v opencode` and restart the app.
- **VS Code can't find `conda`:** the app passes its augmented `PATH` to the
  processes it launches, including Miniconda/Anaconda. If VS Code was already
  open, close all its windows and reopen it from Project Manager; the old
  process keeps the previous environment.
- **OpenCode opens an empty terminal:** Konsole interprets `--session` as its
  own option after `-e`; the app uses `--continue`, which does reach the
  command.
- **Logs:** run from a terminal with `RUST_LOG=debug`.

## Structure

```text
docker/              Docker build file
environment.yml      Native build tools (Rust/Node/pnpm)
scripts/             Docker build, native build, run, local/deb install, KDE
dist/                Local artifacts (ignored by git)
docs/                Documentation screenshots
src/                 Svelte 5 UI
src-tauri/src/       Rust backend, SQLite and launcher
src-tauri/migrations SQLite schema
packaging/           .desktop, service menu and icon templates
```

## Notes

- The database is an index: deleting a project from the app does not delete
  files.
- No shell is executed to launch actions; argument arrays are used instead.
- Git status is cached; it is refreshed on startup, when scanning or with the
  refresh button.
- Conda and Docker are build alternatives; you don't need both.
- The distribution target is `.deb`; AppImage is out of scope for this delivery.

## Author and license

- Author: **Hugo López Fernández**.
- License: [MIT](./LICENSE).
- Created with **OpenCodeV2 + DeepSeek V4.1 Flash 1017**.
