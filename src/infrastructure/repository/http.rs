use crate::domain::{Email, User, UserRepository};
use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest::Url;

#[derive(Clone)]
pub struct HttpUserRepository {
    base_url: String,
    client: Client,
}

impl HttpUserRepository {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            client: Client::new(),
        }
    }

    fn users_url(&self) -> String {
        format!("{}/repository/users", self.base_url)
    }

    fn user_url(&self, id: &str) -> String {
        format!("{}/{}", self.users_url(), id)
    }

    fn user_search_url(&self, email: &Email) -> Result<Url, &'static str> {
        let mut url = Url::parse(&self.users_url()).map_err(|_| "invalid server url")?;
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("email", email.as_str());
        }
        Ok(url)
    }
}

impl UserRepository for HttpUserRepository {
    fn create(&self, user: User) -> Result<(), &'static str> {
        let response = self
            .client
            .post(self.users_url())
            .json(&user)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::CREATED => Ok(()),
            StatusCode::CONFLICT => Err("user already exists"),
            _ => Err("server error"),
        }
    }

    fn get_by_id(&self, id: &str) -> Result<Option<User>, &'static str> {
        let response = self
            .client
            .get(self.user_url(id))
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map(Some).map_err(|_| "invalid server response"),
            StatusCode::NOT_FOUND => Ok(None),
            _ => Err("server error"),
        }
    }

    fn get_by_email(&self, email: &Email) -> Result<Option<User>, &'static str> {
        let response = self
            .client
            .get(self.user_search_url(email)?)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => response.json().map(Some).map_err(|_| "invalid server response"),
            StatusCode::NOT_FOUND => Ok(None),
            StatusCode::BAD_REQUEST => Err("invalid search query"),
            _ => Err("server error"),
        }
    }

    fn update(&self, user: User) -> Result<(), &'static str> {
        let response = self
            .client
            .put(self.user_url(&user.id))
            .json(&user)
            .send()
            .map_err(|_| "failed to reach server")?;

        match response.status() {
            StatusCode::OK => Ok(()),
            StatusCode::NOT_FOUND => Err("user not found"),
            _ => Err("server error"),
        }
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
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
