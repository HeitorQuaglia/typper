use crate::domain::{
    Bookmark, BookmarkRepository, Clap, ClapRepository, Comment, CommentRepository, Email,
    FollowUser, FollowUserRepository, Post, PostRepository, PostTag, PostTagRepository, Tag,
    TagRepository, User, UserRepository,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;

#[derive(Clone)]
pub struct InMemoryUserRepository {
    store: Arc<Mutex<HashMap<String, User>>>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl UserRepository for InMemoryUserRepository {
    fn create(&self, user: User) -> Result<(), &'static str> {
        let mut store: MutexGuard<'_, HashMap<String, User>> = self.store.lock().unwrap();
        if store.contains_key(&user.id) {
            return Err("user already exists");
        }
        store.insert(user.id.clone(), user);
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<User>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.get(id).cloned())
    }

    fn get_by_email(&self, email: &Email) -> Result<Option<User>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.values().find(|u| u.email == *email).cloned())
    }

    fn update(&self, user: User) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if !store.contains_key(&user.id) {
            return Err("user not found");
        }
        store.insert(user.id.clone(), user);
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.remove(id).is_none() {
            return Err("user not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct InMemoryPostRepository {
    store: Arc<Mutex<HashMap<String, Post>>>,
}

impl InMemoryPostRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl PostRepository for InMemoryPostRepository {
    fn create(&self, post: Post) -> Result<(), &'static str> {
        let mut store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        if store.contains_key(&post.id) {
            return Err("post already exists");
        }
        store.insert(post.id.clone(), post);
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store.get(id).cloned())
    }

    fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store.values().find(|p| p.slug == slug).cloned())
    }

    fn get_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store
            .values()
            .filter(|p| p.author_id == author_id)
            .cloned()
            .collect())
    }

    fn update(&self, post: Post) -> Result<(), &'static str> {
        let mut store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        if !store.contains_key(&post.id) {
            return Err("post not found");
        }
        store.insert(post.id.clone(), post);
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.remove(id).is_none() {
            return Err("post not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct InMemoryCommentRepository {
    store: Arc<Mutex<HashMap<String, Comment>>>,
}

impl InMemoryCommentRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl CommentRepository for InMemoryCommentRepository {
    fn create(&self, comment: Comment) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.contains_key(&comment.id) {
            return Err("comment already exists");
        }
        store.insert(comment.id.clone(), comment);
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Comment>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.get(id).cloned())
    }

    fn get_by_post(&self, post_id: &str) -> Result<Vec<Comment>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store
            .values()
            .filter(|c| c.post_id == post_id)
            .cloned()
            .collect())
    }

    fn update(&self, comment: Comment) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if !store.contains_key(&comment.id) {
            return Err("comment not found");
        }
        store.insert(comment.id.clone(), comment);
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.remove(id).is_none() {
            return Err("comment not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct InMemoryTagRepository {
    store: Arc<Mutex<HashMap<String, Tag>>>,
}

impl InMemoryTagRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl TagRepository for InMemoryTagRepository {
    fn create(&self, tag: Tag) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.contains_key(&tag.id) {
            return Err("tag already exists");
        }
        store.insert(tag.id.clone(), tag);
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Tag>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.get(id).cloned())
    }

    fn get_by_slug(&self, slug: &str) -> Result<Option<Tag>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.values().find(|t| t.slug == slug).cloned())
    }
}

#[derive(Clone)]
pub struct InMemoryPostTagRepository {
    store: Arc<Mutex<HashMap<(String, String), PostTag>>>,
}

impl InMemoryPostTagRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl PostTagRepository for InMemoryPostTagRepository {
    fn create(&self, post_tag: PostTag) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (post_tag.post_id.clone(), post_tag.tag_id.clone());
        if store.contains_key(&key) {
            return Err("post tag already exists");
        }
        store.insert(key, post_tag);
        Ok(())
    }

    fn get_by_post(&self, _post_id: &str) -> Result<Vec<Tag>, &'static str> {
        todo!("requires access to TagRepository to fetch full Tag objects")
    }

    fn delete(&self, post_id: &str, tag_id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (post_id.to_string(), tag_id.to_string());
        if store.remove(&key).is_none() {
            return Err("post tag not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct InMemoryClapRepository {
    store: Arc<Mutex<HashMap<String, Clap>>>,
}

impl InMemoryClapRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl ClapRepository for InMemoryClapRepository {
    fn create(&self, clap: Clap) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.contains_key(&clap.id) {
            return Err("clap already exists");
        }
        store.insert(clap.id.clone(), clap);
        Ok(())
    }

    fn get_by_user_and_target(
        &self,
        user_id: &str,
        target_id: &str,
    ) -> Result<Option<Clap>, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store
            .values()
            .find(|c| c.user_id == user_id && c.target_id == target_id)
            .cloned())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        if store.remove(id).is_none() {
            return Err("clap not found");
        }
        Ok(())
    }

    fn count_by_target(&self, target_id: &str) -> Result<u64, &'static str> {
        let store = self.store.lock().unwrap();
        Ok(store.values().filter(|c| c.target_id == target_id).count() as u64)
    }
}

#[derive(Clone)]
pub struct InMemoryFollowUserRepository {
    store: Arc<Mutex<HashMap<(String, String), FollowUser>>>,
}

impl InMemoryFollowUserRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl FollowUserRepository for InMemoryFollowUserRepository {
    fn create(&self, follow: FollowUser) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (follow.follower_id.clone(), follow.following_id.clone());
        if store.contains_key(&key) {
            return Err("follow already exists");
        }
        store.insert(key, follow);
        Ok(())
    }

    fn get_followers(&self, _user_id: &str) -> Result<Vec<User>, &'static str> {
        todo!("requires access to UserRepository to fetch full User objects")
    }

    fn get_following(&self, _user_id: &str) -> Result<Vec<User>, &'static str> {
        todo!("requires access to UserRepository to fetch full User objects")
    }

    fn delete(&self, follower_id: &str, following_id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (follower_id.to_string(), following_id.to_string());
        if store.remove(&key).is_none() {
            return Err("follow not found");
        }
        Ok(())
    }

    fn is_following(&self, follower_id: &str, following_id: &str) -> Result<bool, &'static str> {
        let store = self.store.lock().unwrap();
        let key = (follower_id.to_string(), following_id.to_string());
        Ok(store.contains_key(&key))
    }
}

#[derive(Clone)]
pub struct InMemoryBookmarkRepository {
    store: Arc<Mutex<HashMap<(String, String), Bookmark>>>,
}

impl InMemoryBookmarkRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl BookmarkRepository for InMemoryBookmarkRepository {
    fn create(&self, bookmark: Bookmark) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (bookmark.user_id.clone(), bookmark.post_id.clone());
        if store.contains_key(&key) {
            return Err("bookmark already exists");
        }
        store.insert(key, bookmark);
        Ok(())
    }

    fn get_by_user(&self, _user_id: &str) -> Result<Vec<Post>, &'static str> {
        todo!("requires access to PostRepository to fetch full Post objects")
    }

    fn delete(&self, user_id: &str, post_id: &str) -> Result<(), &'static str> {
        let mut store = self.store.lock().unwrap();
        let key = (user_id.to_string(), post_id.to_string());
        if store.remove(&key).is_none() {
            return Err("bookmark not found");
        }
        Ok(())
    }

    fn is_bookmarked(&self, user_id: &str, post_id: &str) -> Result<bool, &'static str> {
        let store = self.store.lock().unwrap();
        let key = (user_id.to_string(), post_id.to_string());
        Ok(store.contains_key(&key))
    }
}
