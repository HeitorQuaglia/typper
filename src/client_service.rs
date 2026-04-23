use crate::service::{CommentService, PostService, UserService};
use crate::model::{User, Email};

pub struct ClientUserService {
    pub server_addr: String,
}

impl UserService for ClientUserService {
    fn create_user(&self, _username: String, _email: Email, _bio: String, _avatar_url: String) -> Result<User, &'static str> {
        todo!()
    }

    fn get_user(&self, _id: &str) -> Result<Option<User>, &'static str> {
        todo!()
    }

    fn get_user_by_email(&self, _email: &Email) -> Result<Option<User>, &'static str> {
        todo!()
    }

    fn update_user(&self, _id: String, _username: Option<String>, _bio: Option<String>, _avatar_url: Option<String>) -> Result<User, &'static str> {
        todo!()
    }

    fn delete_user(&self, _id: &str) -> Result<(), &'static str> {
        todo!()
    }
}

pub struct ClientPostService {
    pub server_addr: String,
}

impl PostService for ClientPostService {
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

pub struct ClientCommentService {
    pub server_addr: String,
}

impl CommentService for ClientCommentService {
    fn create_comment(&self, _user_id: String, _post_id: String, _content: String, _parent_id: Option<String>) {
        todo!()
    }

    fn delete_comment(&self, _comment_id: String, _user_id: String) {
        todo!()
    }
}
