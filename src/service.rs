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
