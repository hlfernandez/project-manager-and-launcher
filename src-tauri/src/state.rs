use std::path::PathBuf;
use std::sync::Mutex;

use directories::BaseDirs;

use crate::db::Db;
use crate::error::AppError;
use crate::models::EnvironmentInfo;
use crate::services::environment;

pub struct AppPaths {
    #[allow(dead_code)]
    pub data_dir: PathBuf,
    #[allow(dead_code)]
    pub config_dir: PathBuf,
    #[allow(dead_code)]
    pub state_dir: PathBuf,
    pub db_path: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, AppError> {
        let base = BaseDirs::new()
            .ok_or_else(|| AppError::msg("Non se puido determinar o directorio home"))?;

        let data_dir = base.data_dir().join("project-manager");
        let config_dir = base.config_dir().join("project-manager");
        let state_dir = base
            .state_dir()
            .unwrap_or(base.data_dir())
            .join("project-manager");

        std::fs::create_dir_all(&data_dir)?;
        std::fs::create_dir_all(&config_dir)?;
        std::fs::create_dir_all(&state_dir)?;

        Ok(Self {
            db_path: data_dir.join("projects.db"),
            data_dir,
            config_dir,
            state_dir,
        })
    }
}

pub struct AppState {
    pub db: Db,
    #[allow(dead_code)]
    pub paths: AppPaths,
    environment: Mutex<Option<EnvironmentInfo>>,
}

impl AppState {
    pub fn new(db: Db, paths: AppPaths) -> Self {
        Self {
            db,
            paths,
            environment: Mutex::new(None),
        }
    }

    pub fn environment(&self) -> EnvironmentInfo {
        let mut guard = self
            .environment
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if guard.is_none() {
            *guard = Some(environment::detect());
        }

        guard
            .clone()
            .expect("o entorno sempre está inicializado despois de detectar")
    }

    pub fn refresh_environment(&self) -> EnvironmentInfo {
        let detected = environment::detect();
        let mut guard = self
            .environment
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = Some(detected.clone());
        detected
    }
}
