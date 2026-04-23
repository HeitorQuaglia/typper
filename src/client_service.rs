use crate::service::{CommentService, PostService};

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
