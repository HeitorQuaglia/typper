use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use crate::domain::{Email, User, UserService};
use crate::server::ServerUserService;

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<Mutex<ServerUserService>>,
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

#[derive(Deserialize)]
pub struct UserSearchRequest {
    pub email: Option<String>,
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
        .route("/repository/users", post(create_repository_user).get(search_repository_user))
        .route("/repository/users/{id}", get(get_repository_user).put(update_repository_user).delete(delete_repository_user))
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

async fn create_repository_user(
    State(state): State<AppState>,
    Json(user): Json<User>,
) -> StatusCode {
    let service = state.user_service.lock().unwrap();

    match service.repository.create(user) {
        Ok(()) => StatusCode::CREATED,
        Err("user already exists") => StatusCode::CONFLICT,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn get_repository_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, StatusCode> {
    let service = state.user_service.lock().unwrap();

    match service.repository.get_by_id(&id) {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn search_repository_user(
    State(state): State<AppState>,
    Query(query): Query<UserSearchRequest>,
) -> Result<Json<User>, StatusCode> {
    let email = query.email.ok_or(StatusCode::BAD_REQUEST)?;
    let email = Email::new(&email).map_err(|_| StatusCode::BAD_REQUEST)?;
    let service = state.user_service.lock().unwrap();

    match service.repository.get_by_email(&email) {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn update_repository_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(user): Json<User>,
) -> StatusCode {
    if user.id != id {
        return StatusCode::BAD_REQUEST;
    }

    let service = state.user_service.lock().unwrap();

    match service.repository.update(user) {
        Ok(()) => StatusCode::OK,
        Err("user not found") => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn delete_repository_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> StatusCode {
    let service = state.user_service.lock().unwrap();

    match service.repository.delete(&id) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err("user not found") => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
