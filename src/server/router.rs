use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

use crate::domain::{Email, Post, PostService, User, UserService};
use crate::server::{ServerPostService, ServerUserService};

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<Mutex<ServerUserService>>,
    pub post_service: Arc<Mutex<ServerPostService>>,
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

#[derive(Deserialize)]
pub struct CreatePostRequest {
    pub author_id: String,
    pub title: String,
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdatePostRequest {
    pub author_id: String,
    pub title: Option<String>,
    pub content: Option<String>,
}

#[derive(Deserialize)]
pub struct PublishPostRequest {
    pub author_id: String,
}

#[derive(Deserialize)]
pub struct DeletePostRequest {
    pub author_id: String,
}

#[derive(Serialize, Clone)]
pub struct UserResponse {
    pub id: String,
    pub username: String,
    pub email: String,
    pub bio: String,
    pub avatar_url: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl From<crate::domain::User> for UserResponse {
    fn from(user: crate::domain::User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email.as_str().to_string(),
            bio: user.bio,
            avatar_url: user.avatar_url,
            created_at: user.created_at,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct PostResponse {
    pub id: String,
    pub author_id: String,
    pub title: String,
    pub slug: String,
    pub content_raw: String,
    pub excerpt: String,
    pub cover_image_url: String,
    pub status: crate::domain::PostStatus,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub clap_count: u64,
    pub comment_count: u64,
}

impl From<Post> for PostResponse {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            author_id: post.author_id,
            title: post.title,
            slug: post.slug,
            content_raw: post.content_raw,
            excerpt: post.excerpt,
            cover_image_url: post.cover_image_url,
            status: post.status,
            published_at: post.published_at,
            created_at: post.created_at,
            updated_at: post.updated_at,
            clap_count: post.clap_count,
            comment_count: post.comment_count,
        }
    }
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/users", post(create_user).get(list_users))
        .route(
            "/users/{id}",
            get(get_user).put(update_user).delete(delete_user),
        )
        .route("/users/{author_id}/posts", get(get_posts_by_author))
        .route("/posts", post(create_post))
        .route(
            "/posts/{id}",
            get(get_post).put(update_post).delete(delete_post),
        )
        .route("/posts/{id}/publish", post(publish_post))
        .route(
            "/repository/users",
            post(create_repository_user).get(search_repository_user),
        )
        .route(
            "/repository/users/{id}",
            get(get_repository_user)
                .put(update_repository_user)
                .delete(delete_repository_user),
        )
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

async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<UserSearchRequest>,
) -> Result<Json<Vec<UserResponse>>, StatusCode> {
    let Some(email) = query.email else {
        return Ok(Json(vec![]));
    };
    let email = Email::new(&email).map_err(|_| StatusCode::BAD_REQUEST)?;
    let service = state.user_service.lock().unwrap();

    match service.get_user_by_email(&email) {
        Ok(Some(user)) => Ok(Json(vec![UserResponse::from(user)])),
        Ok(None) => Ok(Json(vec![])),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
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

async fn delete_user(State(state): State<AppState>, Path(id): Path<String>) -> StatusCode {
    let service = state.user_service.lock().unwrap();

    match service.delete_user(&id) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::NOT_FOUND,
    }
}

async fn create_post(
    State(state): State<AppState>,
    Json(payload): Json<CreatePostRequest>,
) -> Result<(StatusCode, Json<PostResponse>), StatusCode> {
    let service = state.post_service.lock().unwrap();

    match service.create_post(payload.author_id, payload.title, payload.content) {
        Ok(post) => Ok((StatusCode::CREATED, Json(PostResponse::from(post)))),
        Err("author is required") | Err("title is required") => Err(StatusCode::BAD_REQUEST),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PostResponse>, StatusCode> {
    let service = state.post_service.lock().unwrap();

    match service.get_post(&id) {
        Ok(Some(post)) => Ok(Json(PostResponse::from(post))),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_posts_by_author(
    State(state): State<AppState>,
    Path(author_id): Path<String>,
) -> Result<Json<Vec<PostResponse>>, StatusCode> {
    let service = state.post_service.lock().unwrap();

    match service.get_posts_by_author(&author_id) {
        Ok(posts) => Ok(Json(posts.into_iter().map(PostResponse::from).collect())),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn update_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdatePostRequest>,
) -> Result<Json<PostResponse>, StatusCode> {
    let service = state.post_service.lock().unwrap();

    match service.update_post(id, payload.author_id, payload.title, payload.content) {
        Ok(post) => Ok(Json(PostResponse::from(post))),
        Err("post not found") => Err(StatusCode::NOT_FOUND),
        Err("title is required") => Err(StatusCode::BAD_REQUEST),
        Err("post belongs to another author") => Err(StatusCode::FORBIDDEN),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn publish_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<PublishPostRequest>,
) -> Result<Json<PostResponse>, StatusCode> {
    let service = state.post_service.lock().unwrap();

    match service.publish_post(id, payload.author_id) {
        Ok(post) => Ok(Json(PostResponse::from(post))),
        Err("post not found") => Err(StatusCode::NOT_FOUND),
        Err("post belongs to another author") => Err(StatusCode::FORBIDDEN),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn delete_post(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(payload): Query<DeletePostRequest>,
) -> StatusCode {
    let service = state.post_service.lock().unwrap();

    match service.delete_post(&id, &payload.author_id) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err("post not found") => StatusCode::NOT_FOUND,
        Err("post belongs to another author") => StatusCode::FORBIDDEN,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::{InMemoryPostRepository, InMemoryUserRepository};
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use tower::ServiceExt;

    fn app() -> Router {
        let user_service = ServerUserService::new(Box::new(InMemoryUserRepository::new()));
        let post_service = ServerPostService::new(Box::new(InMemoryPostRepository::new()));
        let state = AppState {
            user_service: Arc::new(Mutex::new(user_service)),
            post_service: Arc::new(Mutex::new(post_service)),
        };

        create_router(state)
    }

    async fn json_request(
        app: Router,
        method: &str,
        uri: &str,
        payload: Value,
    ) -> (StatusCode, Value) {
        let response = app
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let value = serde_json::from_slice(&body).unwrap_or(Value::Null);

        (status, value)
    }

    #[tokio::test]
    async fn creates_user_then_post() {
        let app = app();
        let (user_status, user) = json_request(
            app.clone(),
            "POST",
            "/users",
            json!({
                "username": "hugo",
                "email": "hugo@example.com",
                "bio": "writer",
                "avatar_url": ""
            }),
        )
        .await;

        assert_eq!(user_status, StatusCode::CREATED);

        let author_id = user["id"].as_str().unwrap();
        let (post_status, post) = json_request(
            app,
            "POST",
            "/posts",
            json!({
                "author_id": author_id,
                "title": "Hello Typper",
                "content": "First body"
            }),
        )
        .await;

        assert_eq!(post_status, StatusCode::CREATED);
        assert_eq!(post["author_id"], author_id);
        assert_eq!(post["status"], "Draft");
    }

    #[tokio::test]
    async fn updates_and_publishes_post() {
        let app = app();
        let (_, user) = json_request(
            app.clone(),
            "POST",
            "/users",
            json!({
                "username": "ana",
                "email": "ana@example.com",
                "bio": "",
                "avatar_url": ""
            }),
        )
        .await;
        let author_id = user["id"].as_str().unwrap();
        let (_, post) = json_request(
            app.clone(),
            "POST",
            "/posts",
            json!({
                "author_id": author_id,
                "title": "Draft",
                "content": ""
            }),
        )
        .await;
        let post_id = post["id"].as_str().unwrap();

        let (update_status, updated) = json_request(
            app.clone(),
            "PUT",
            &format!("/posts/{post_id}"),
            json!({
                "author_id": author_id,
                "title": null,
                "content": "Edited body"
            }),
        )
        .await;

        assert_eq!(update_status, StatusCode::OK);
        assert_eq!(updated["content_raw"], "Edited body");

        let (publish_status, published) = json_request(
            app,
            "POST",
            &format!("/posts/{post_id}/publish"),
            json!({ "author_id": author_id }),
        )
        .await;

        assert_eq!(publish_status, StatusCode::OK);
        assert_eq!(published["status"], "Published");
        assert!(published["published_at"].is_string());
    }
}
