use typper::infrastructure::InMemoryUserRepository;
use typper::server::{AppState, ServerUserService, router};
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo = InMemoryUserRepository::new();
    let user_service = ServerUserService {
        repository: Box::new(repo),
    };
    let state = AppState {
        user_service: Arc::new(Mutex::new(Box::new(user_service))),
    };

    let app = router::create_router(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server listening on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
