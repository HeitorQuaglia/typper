use crate::model::{User, Email};

pub trait UserService {
    fn create_user(&self, username: String, email: Email, bio: String, avatar_url: String) -> Result<User, &'static str>;
    fn get_user(&self, id: &str) -> Result<Option<User>, &'static str>;
    fn get_user_by_email(&self, email: &Email) -> Result<Option<User>, &'static str>;
    fn update_user(&self, id: String, username: Option<String>, bio: Option<String>, avatar_url: Option<String>) -> Result<User, &'static str>;
    fn delete_user(&self, id: &str) -> Result<(), &'static str>;
}

pub trait PostService {
    fn create_post(&self, author_id: String, title: String, content: String);
    fn update_post(&self, post_id: String, author_id: String, title: Option<String>, content: Option<String>);
    fn publish_post(&self, post_id: String, author_id: String);
    fn archive_post(&self, post_id: String, author_id: String);
}

pub trait CommentService {
    fn create_comment(&self, user_id: String, post_id: String, content: String, parent_id: Option<String>);
    fn delete_comment(&self, comment_id: String, user_id: String);
}
