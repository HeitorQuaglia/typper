use super::model::{Email, Post, User};

pub trait UserService {
    fn create_user(
        &self,
        username: String,
        email: Email,
        bio: String,
        avatar_url: String,
    ) -> Result<User, &'static str>;
    fn get_user(&self, id: &str) -> Result<Option<User>, &'static str>;
    fn get_user_by_email(&self, email: &Email) -> Result<Option<User>, &'static str>;
    fn update_user(
        &self,
        id: String,
        username: Option<String>,
        bio: Option<String>,
        avatar_url: Option<String>,
    ) -> Result<User, &'static str>;
    fn delete_user(&self, id: &str) -> Result<(), &'static str>;
}

pub trait PostService {
    fn create_post(
        &self,
        author_id: String,
        title: String,
        content: String,
    ) -> Result<Post, &'static str>;
    fn get_post(&self, post_id: &str) -> Result<Option<Post>, &'static str>;
    fn get_posts_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str>;
    fn update_post(
        &self,
        post_id: String,
        author_id: String,
        title: Option<String>,
        content: Option<String>,
    ) -> Result<Post, &'static str>;
    fn publish_post(&self, post_id: String, author_id: String) -> Result<Post, &'static str>;
    fn delete_post(&self, post_id: &str, author_id: &str) -> Result<(), &'static str>;
}

pub trait CommentService {
    fn create_comment(
        &self,
        user_id: String,
        post_id: String,
        content: String,
        parent_id: Option<String>,
    );
    fn delete_comment(&self, comment_id: String, user_id: String);
}
