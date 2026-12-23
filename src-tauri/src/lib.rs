use directories::BaseDirs;
use tauri::{Emitter, Manager};

use crate::state::{AppPaths, AppState};

mod commands;
mod db;
mod error;
mod models;
mod services;
mod state;

pub fn run() {
    if std::env::args().any(|arg| arg == "--version" || arg == "-V") {
        println!("Project Manager {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            handle_cli_args(app, &argv);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            tracing_subscriber::fmt()
                .with_env_filter(
                    tracing_subscriber::EnvFilter::try_from_default_env()
                        .unwrap_or_else(|_| "project_manager_lib=info".into()),
                )
                .init();

            let paths = AppPaths::discover()?;
            let database = db::open(&paths.db_path)?;

            {
                let conn = db::lock(&database)?;
                if let Some(base) = BaseDirs::new() {
                    let default_root = base.home_dir().join("opt/git");
                    db::scan_roots::ensure_default(&conn, &default_root)?;
                }

                match services::action_packs::reload(&conn, &paths.config_dir) {
                    Ok(errors) => {
                        for error in errors {
                            tracing::warn!("{error}");
                        }
                    }
                    Err(error) => {
                        tracing::warn!(%error, "non se puideron cargar os packs de accións");
                    }
                }
            }

            app.manage(AppState::new(database, paths));

            let handle = app.handle().clone();
            let args: Vec<String> = std::env::args().collect();
            handle_cli_args(&handle, &args);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::projects::list_projects,
            commands::projects::get_project,
            commands::projects::add_project,
            commands::projects::update_project,
            commands::projects::archive_project,
            commands::projects::set_project_tags,
            commands::projects::set_project_urls,
            commands::projects::set_project_hidden_actions,
            commands::projects::delete_project,
            commands::projects::refresh_project,
            commands::projects::refresh_projects,
            commands::actions::list_actions,
            commands::actions::update_action_settings,
            commands::actions::upsert_action,
            commands::actions::delete_action,
            commands::actions::reset_action,
            commands::action_packs::reload_project_action_packs,
            commands::action_packs::set_project_action_pack_enabled,
            commands::launch::launch_project,
            commands::scan::scan_roots,
            commands::scan::list_scan_roots,
            commands::scan::set_scan_roots,
            commands::settings::get_settings,
            commands::settings::update_setting,
            commands::settings::get_environment,
            commands::settings::detect_environment,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar Project Manager");
}

fn handle_cli_args(app: &tauri::AppHandle, args: &[String]) {
    if let Some(position) = args.iter().position(|arg| arg == "--add") {
        if let Some(path) = args.get(position + 1) {
            if let Some(state) = app.try_state::<AppState>() {
                match commands::projects::add_project_internal(&state, path) {
                    Ok(project) => {
                        let _ = app.emit("project://added", project.id);
                    }
                    Err(error) => {
                        tracing::error!("{error}");
                        let _ = app.emit(
                            "launch://failed",
                            serde_json::json!({ "message": error.to_string() }),
                        );
                    }
                }
            }
        }
    }

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
