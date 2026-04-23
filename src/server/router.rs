use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use crate::domain::{Email, UserService};

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<Mutex<Box<dyn UserService + Send>>>,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
    pub bio: String,
    pub avatar_url: String,
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub email: String,
    pub bio: String,
    pub avatar_url: String,
}

impl From<crate::domain::User> for UserResponse {
    fn from(user: crate::domain::User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email.as_str().to_string(),
            bio: user.bio,
            avatar_url: user.avatar_url,
        }
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/users", post(create_user).get(list_users))
        .route("/users/{id}", get(get_user).put(update_user).delete(delete_user))
        .with_state(state)
}

async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<UserResponse>), StatusCode> {
    let service = state.user_service.lock().unwrap();
    let email = Email::new(&payload.email).map_err(|_| StatusCode::BAD_REQUEST)?;

    match service.create_user(payload.username, email, payload.bio, payload.avatar_url) {
        Ok(user) => Ok((StatusCode::CREATED, Json(UserResponse::from(user)))),
        Err(_) => Err(StatusCode::CONFLICT),
    }
}

async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<UserResponse>, StatusCode> {
    let service = state.user_service.lock().unwrap();

    match service.get_user(&id) {
        Ok(Some(user)) => Ok(Json(UserResponse::from(user))),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn list_users(State(_state): State<AppState>) -> Json<Vec<UserResponse>> {
    Json(vec![])
}

async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>, StatusCode> {
    let service = state.user_service.lock().unwrap();

    match service.update_user(id, payload.username, payload.bio, payload.avatar_url) {
        Ok(user) => Ok(Json(UserResponse::from(user))),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> StatusCode {
    let service = state.user_service.lock().unwrap();

    match service.delete_user(&id) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::NOT_FOUND,
    }
}
