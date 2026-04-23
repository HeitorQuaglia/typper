use super::model::{Post, User, Comment, Tag, PostTag, Clap, FollowUser, Bookmark, Email};

pub trait UserRepository: Send {
    fn create(&self, user: User) -> Result<(), &'static str>;
    fn get_by_id(&self, id: &str) -> Result<Option<User>, &'static str>;
    fn get_by_email(&self, email: &Email) -> Result<Option<User>, &'static str>;
    fn update(&self, user: User) -> Result<(), &'static str>;
    fn delete(&self, id: &str) -> Result<(), &'static str>;
}

pub trait PostRepository {
    fn create(&self, post: Post) -> Result<(), &'static str>;
    fn get_by_id(&self, id: &str) -> Result<Option<Post>, &'static str>;
    fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, &'static str>;
    fn get_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str>;
    fn update(&self, post: Post) -> Result<(), &'static str>;
    fn delete(&self, id: &str) -> Result<(), &'static str>;
}

pub trait CommentRepository {
    fn create(&self, comment: Comment) -> Result<(), &'static str>;
    fn get_by_id(&self, id: &str) -> Result<Option<Comment>, &'static str>;
    fn get_by_post(&self, post_id: &str) -> Result<Vec<Comment>, &'static str>;
    fn update(&self, comment: Comment) -> Result<(), &'static str>;
    fn delete(&self, id: &str) -> Result<(), &'static str>;
}

pub trait TagRepository {
    fn create(&self, tag: Tag) -> Result<(), &'static str>;
    fn get_by_id(&self, id: &str) -> Result<Option<Tag>, &'static str>;
    fn get_by_slug(&self, slug: &str) -> Result<Option<Tag>, &'static str>;
}

pub trait PostTagRepository {
    fn create(&self, post_tag: PostTag) -> Result<(), &'static str>;
    fn get_by_post(&self, post_id: &str) -> Result<Vec<Tag>, &'static str>;
    fn delete(&self, post_id: &str, tag_id: &str) -> Result<(), &'static str>;
}

pub trait ClapRepository {
    fn create(&self, clap: Clap) -> Result<(), &'static str>;
    fn get_by_user_and_target(&self, user_id: &str, target_id: &str) -> Result<Option<Clap>, &'static str>;
    fn delete(&self, id: &str) -> Result<(), &'static str>;
    fn count_by_target(&self, target_id: &str) -> Result<u64, &'static str>;
}

pub trait FollowUserRepository {
    fn create(&self, follow: FollowUser) -> Result<(), &'static str>;
    fn get_followers(&self, user_id: &str) -> Result<Vec<User>, &'static str>;
    fn get_following(&self, user_id: &str) -> Result<Vec<User>, &'static str>;
    fn delete(&self, follower_id: &str, following_id: &str) -> Result<(), &'static str>;
    fn is_following(&self, follower_id: &str, following_id: &str) -> Result<bool, &'static str>;
}

pub trait BookmarkRepository {
    fn create(&self, bookmark: Bookmark) -> Result<(), &'static str>;
    fn get_by_user(&self, user_id: &str) -> Result<Vec<Post>, &'static str>;
    fn delete(&self, user_id: &str, post_id: &str) -> Result<(), &'static str>;
    fn is_bookmarked(&self, user_id: &str, post_id: &str) -> Result<bool, &'static str>;
}
