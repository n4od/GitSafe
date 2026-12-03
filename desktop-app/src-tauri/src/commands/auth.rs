//! Authentication commands.

use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::auth::service::AuthService;
use crate::auth::types::AuthSnapshot;
use crate::error::AppError;

#[tauri::command]
pub fn auth_get_snapshot(service: State<'_, Arc<AuthService>>) -> AuthSnapshot {
    service.snapshot()
}

#[tauri::command]
pub async fn auth_start(
    app: AppHandle,
    service: State<'_, Arc<AuthService>>,
) -> Result<AuthSnapshot, AppError> {
    let service = Arc::clone(&*service);
    service.start(app).await
}

#[tauri::command]
pub fn auth_cancel(app: AppHandle, service: State<'_, Arc<AuthService>>) -> AuthSnapshot {
    service.cancel(&app);
    service.snapshot()
}

#[tauri::command]
pub fn auth_sign_out(app: AppHandle, service: State<'_, Arc<AuthService>>) -> AuthSnapshot {
    service.sign_out(&app);
    service.snapshot()
}

#[tauri::command]
pub async fn auth_refresh(
    app: AppHandle,
    service: State<'_, Arc<AuthService>>,
) -> Result<AuthSnapshot, AppError> {
    let service = Arc::clone(&*service);
    service.refresh(&app).await;
    Ok(service.snapshot())
}
