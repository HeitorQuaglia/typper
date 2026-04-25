use std::sync::{Arc, Mutex};
use typper::infrastructure::{InMemoryPostRepository, InMemoryUserRepository};
use typper::server::{AppState, ServerPostService, ServerUserService, router};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo = InMemoryUserRepository::new();
    let user_service = ServerUserService {
        repository: Box::new(repo),
    };
    let post_service = ServerPostService::new(Box::new(InMemoryPostRepository::new()));
    let state = AppState {
        user_service: Arc::new(Mutex::new(user_service)),
        post_service: Arc::new(Mutex::new(post_service)),
    };

    let app = router::create_router(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server listening on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
