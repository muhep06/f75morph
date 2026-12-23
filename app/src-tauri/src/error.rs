use serde::Serialize;
use specta::Type;

/// Serialized to the frontend as `{ code, message }`.
#[derive(Debug, Clone, Serialize, Type, thiserror::Error)]
#[error("{code:?}: {message}")]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    Settings,
    Autostart,
    WorkerStopped,
    KeyMapping,
    Update,
}

impl AppError {
    pub fn settings(err: impl std::fmt::Display) -> Self {
        Self {
            code: ErrorCode::Settings,
            message: err.to_string(),
        }
    }

    pub fn autostart(err: impl std::fmt::Display) -> Self {
        Self {
            code: ErrorCode::Autostart,
            message: err.to_string(),
        }
    }

    pub fn key_mapping(err: impl std::fmt::Display) -> Self {
        Self {
            code: ErrorCode::KeyMapping,
            message: err.to_string(),
        }
    }

    pub fn update(err: impl std::fmt::Display) -> Self {
        Self {
            code: ErrorCode::Update,
            message: err.to_string(),
        }
    }

    pub fn worker_stopped() -> Self {
        Self {
            code: ErrorCode::WorkerStopped,
            message: "device worker is not running".into(),
        }
    }
}
