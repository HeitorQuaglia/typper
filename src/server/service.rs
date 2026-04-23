use crate::domain::{CommentService, PostService, UserService, User, Email, UserRepository};
use chrono::Utc;
use uuid::Uuid;

pub struct ServerUserService {
    pub repository: Box<dyn UserRepository>,
}

impl ServerUserService {
    pub fn new(repository: Box<dyn UserRepository>) -> Self {
        Self { repository }
    }
}

impl UserService for ServerUserService {
    fn create_user(&self, username: String, email: Email, bio: String, avatar_url: String) -> Result<User, &'static str> {
        let user = User {
            id: Uuid::new_v4().to_string(),
            username,
            email,
            bio,
            avatar_url,
            created_at: Utc::now(),
        };
        self.repository.create(user.clone())?;
        Ok(user)
    }

    fn get_user(&self, id: &str) -> Result<Option<User>, &'static str> {
        self.repository.get_by_id(id)
    }

    fn get_user_by_email(&self, email: &Email) -> Result<Option<User>, &'static str> {
        self.repository.get_by_email(email)
    }

    fn update_user(&self, id: String, username: Option<String>, bio: Option<String>, avatar_url: Option<String>) -> Result<User, &'static str> {
        let mut user = self.repository.get_by_id(&id)?
            .ok_or("user not found")?;

        if let Some(new_username) = username {
            user.username = new_username;
        }
        if let Some(new_bio) = bio {
            user.bio = new_bio;
        }
        if let Some(new_avatar_url) = avatar_url {
            user.avatar_url = new_avatar_url;
        }

        self.repository.update(user.clone())?;
        Ok(user)
    }

    fn delete_user(&self, id: &str) -> Result<(), &'static str> {
        self.repository.delete(id)
    }
}

pub struct ServerPostService;

impl PostService for ServerPostService {
    fn create_post(&self, _author_id: String, _title: String, _content: String) {
        todo!()
    }

    fn update_post(&self, _post_id: String, _author_id: String, _title: Option<String>, _content: Option<String>) {
        todo!()
    }

    fn publish_post(&self, _post_id: String, _author_id: String) {
        todo!()
    }

    fn archive_post(&self, _post_id: String, _author_id: String) {
        todo!()
    }
}

pub struct ServerCommentService;

impl CommentService for ServerCommentService {
    fn create_comment(&self, _user_id: String, _post_id: String, _content: String, _parent_id: Option<String>) {
        todo!()
    }

    fn delete_comment(&self, _comment_id: String, _user_id: String) {
        todo!()
    }
}
