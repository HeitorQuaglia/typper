use crate::domain::{CommentService, Email, Post, PostService, User, UserService};
use reqwest::blocking::Client;
use reqwest::{StatusCode, Url};
use serde::Serialize;

pub struct ClientUserService {
    pub server_addr: String,
    client: Client,
}

impl ClientUserService {
    pub fn new(server_addr: impl Into<String>) -> Self {
        Self {
            server_addr: server_addr.into().trim_end_matches('/').to_string(),
            client: Client::new(),
        }
    }

    fn users_url(&self) -> String {
        format!("{}/users", self.server_addr)
    }

    fn user_url(&self, id: &str) -> String {
        format!("{}/users/{}", self.server_addr, id)
    }

    fn user_search_url(&self, email: &Email) -> Result<Url, &'static str> {
        let mut url = Url::parse(&self.users_url()).map_err(|_| "invalid server url")?;
        url.query_pairs_mut().append_pair("email", email.as_str());
        Ok(url)
    }
}

#[derive(Serialize)]
struct CreateUserRequest {
    username: String,
    email: String,
    bio: String,
    avatar_url: String,
}

#[derive(Serialize)]
struct UpdateUserRequest {
    username: Option<String>,
    bio: Option<String>,
    avatar_url: Option<String>,
}

impl UserService for ClientUserService {
    fn create_user(
        &self,
        username: String,
        email: Email,
        bio: String,
        avatar_url: String,
    ) -> Result<User, &'static str> {
        let payload = CreateUserRequest {
            username,
            email: email.as_str().to_string(),
            bio,
            avatar_url,
        };
        let response = self
            .client
            .post(self.users_url())
            .json(&payload)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::CREATED => response.json().map_err(|_| "invalid server response"),
            StatusCode::BAD_REQUEST => Err("invalid user data"),
            StatusCode::CONFLICT => Err("user already exists"),
            _ => Err("server error"),
        }
    }

    fn get_user(&self, id: &str) -> Result<Option<User>, &'static str> {
        let response = self
            .client
            .get(self.user_url(id))
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response
                .json()
                .map(Some)
                .map_err(|_| "invalid server response"),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err("server error"),
        }
    }

    fn get_user_by_email(&self, email: &Email) -> Result<Option<User>, &'static str> {
        let response = self
            .client
            .get(self.user_search_url(email)?)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response
                .json::<Vec<User>>()
                .map(|mut users| users.pop())
                .map_err(|_| "invalid server response"),
            StatusCode::BAD_REQUEST => Err("invalid search query"),
            _ => Err("server error"),
        }
    }

    fn update_user(
        &self,
        id: String,
        username: Option<String>,
        bio: Option<String>,
        avatar_url: Option<String>,
    ) -> Result<User, &'static str> {
        let payload = UpdateUserRequest {
            username,
            bio,
            avatar_url,
        };
        let response = self
            .client
            .put(self.user_url(&id))
            .json(&payload)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map_err(|_| "invalid server response"),
            StatusCode::NOT_FOUND => Err("user not found"),
            _ => Err("server error"),
        }
    }

    fn delete_user(&self, id: &str) -> Result<(), &'static str> {
        let response = self
            .client
            .delete(self.user_url(id))
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::NO_CONTENT => Ok(()),
            StatusCode::NOT_FOUND => Err("user not found"),
            _ => Err("server error"),
        }
    }
}

pub struct ClientPostService {
    pub server_addr: String,
    client: Client,
}

impl ClientPostService {
    pub fn new(server_addr: impl Into<String>) -> Self {
        Self {
            server_addr: server_addr.into().trim_end_matches('/').to_string(),
            client: Client::new(),
        }
    }

    fn posts_url(&self) -> String {
        format!("{}/posts", self.server_addr)
    }

    fn post_url(&self, id: &str) -> String {
        format!("{}/posts/{}", self.server_addr, id)
    }

    fn delete_post_url(&self, id: &str, author_id: &str) -> Result<Url, &'static str> {
        let mut url = Url::parse(&self.post_url(id)).map_err(|_| "invalid server url")?;
        url.query_pairs_mut().append_pair("author_id", author_id);
        Ok(url)
    }

    fn publish_url(&self, id: &str) -> String {
        format!("{}/posts/{}/publish", self.server_addr, id)
    }

    fn author_posts_url(&self, author_id: &str) -> String {
        format!("{}/users/{}/posts", self.server_addr, author_id)
    }
}

#[derive(Serialize)]
struct CreatePostRequest {
    author_id: String,
    title: String,
    content: String,
}

#[derive(Serialize)]
struct UpdatePostRequest {
    author_id: String,
    title: Option<String>,
    content: Option<String>,
}

#[derive(Serialize)]
struct PublishPostRequest {
    author_id: String,
}

impl PostService for ClientPostService {
    fn create_post(
        &self,
        author_id: String,
        title: String,
        content: String,
    ) -> Result<Post, &'static str> {
        let payload = CreatePostRequest {
            author_id,
            title,
            content,
        };
        let response = self
            .client
            .post(self.posts_url())
            .json(&payload)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::CREATED => response.json().map_err(|_| "invalid server response"),
            StatusCode::BAD_REQUEST => Err("invalid post data"),
            _ => Err("server error"),
        }
    }

    fn get_post(&self, post_id: &str) -> Result<Option<Post>, &'static str> {
        let response = self
            .client
            .get(self.post_url(post_id))
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response
                .json()
                .map(Some)
                .map_err(|_| "invalid server response"),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err("server error"),
        }
    }

    fn get_posts_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str> {
        let response = self
            .client
            .get(self.author_posts_url(author_id))
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map_err(|_| "invalid server response"),
            _ => Err("server error"),
        }
    }

    fn update_post(
        &self,
        post_id: String,
        author_id: String,
        title: Option<String>,
        content: Option<String>,
    ) -> Result<Post, &'static str> {
        let payload = UpdatePostRequest {
            author_id,
            title,
            content,
        };
        let response = self
            .client
            .put(self.post_url(&post_id))
            .json(&payload)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map_err(|_| "invalid server response"),
            StatusCode::BAD_REQUEST => Err("invalid post data"),
            StatusCode::FORBIDDEN => Err("post belongs to another author"),
            StatusCode::NOT_FOUND => Err("post not found"),
            _ => Err("server error"),
        }
    }

    fn publish_post(&self, post_id: String, author_id: String) -> Result<Post, &'static str> {
        let payload = PublishPostRequest { author_id };
        let response = self
            .client
            .post(self.publish_url(&post_id))
            .json(&payload)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map_err(|_| "invalid server response"),
            StatusCode::FORBIDDEN => Err("post belongs to another author"),
            StatusCode::NOT_FOUND => Err("post not found"),
            _ => Err("server error"),
        }
    }

    fn delete_post(&self, post_id: &str, author_id: &str) -> Result<(), &'static str> {
        let response = self
            .client
            .delete(self.delete_post_url(post_id, author_id)?)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::NO_CONTENT => Ok(()),
            StatusCode::FORBIDDEN => Err("post belongs to another author"),
            StatusCode::NOT_FOUND => Err("post not found"),
            _ => Err("server error"),
        }
    }
}

pub struct ClientCommentService {
    pub server_addr: String,
}

impl CommentService for ClientCommentService {
    fn create_comment(
        &self,
        _user_id: String,
        _post_id: String,
        _content: String,
        _parent_id: Option<String>,
    ) {
        todo!()
    }

    fn delete_comment(&self, _comment_id: String, _user_id: String) {
        todo!()
    }
}
