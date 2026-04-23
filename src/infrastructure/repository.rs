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

pub struct InMemoryPostRepository {
    store: Arc<Mutex<HashMap<String, Post>>>,
}

impl PostRepository for InMemoryPostRepository {
    fn create(&self, post: Post) -> Result<(), &'static str> {
        let mut store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        store.insert(post.id.clone(), post);
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store.values().find(|u| u.id == *id).cloned())
    }

    fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store.values().find(|u| u.slug == *slug).cloned())
    }

    fn get_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str> {
        let store: MutexGuard<'_, HashMap<String, Post>> = self.store.lock().unwrap();
        Ok(store.values().filter(|u| u.author_id == author_id).cloned().collect())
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
            return Err("user not found");
        }
        Ok(())
    }
}

pub struct InMemoryCommentRepository;

impl CommentRepository for InMemoryCommentRepository {
    fn create(&self, _comment: Comment) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_id(&self, _id: &str) -> Result<Option<Comment>, &'static str> {
        todo!()
    }

    fn get_by_post(&self, _post_id: &str) -> Result<Vec<Comment>, &'static str> {
        todo!()
    }

    fn update(&self, _comment: Comment) -> Result<(), &'static str> {
        todo!()
    }

    fn delete(&self, _id: &str) -> Result<(), &'static str> {
        todo!()
    }
}

pub struct InMemoryTagRepository;

impl TagRepository for InMemoryTagRepository {
    fn create(&self, _tag: Tag) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_id(&self, _id: &str) -> Result<Option<Tag>, &'static str> {
        todo!()
    }

    fn get_by_slug(&self, _slug: &str) -> Result<Option<Tag>, &'static str> {
        todo!()
    }
}

pub struct InMemoryPostTagRepository;

impl PostTagRepository for InMemoryPostTagRepository {
    fn create(&self, _post_tag: PostTag) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_post(&self, _post_id: &str) -> Result<Vec<Tag>, &'static str> {
        todo!()
    }

    fn delete(&self, _post_id: &str, _tag_id: &str) -> Result<(), &'static str> {
        todo!()
    }
}

pub struct InMemoryClapRepository;

impl ClapRepository for InMemoryClapRepository {
    fn create(&self, _clap: Clap) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_user_and_target(
        &self,
        _user_id: &str,
        _target_id: &str,
    ) -> Result<Option<Clap>, &'static str> {
        todo!()
    }

    fn delete(&self, _id: &str) -> Result<(), &'static str> {
        todo!()
    }

    fn count_by_target(&self, _target_id: &str) -> Result<u64, &'static str> {
        todo!()
    }
}

pub struct InMemoryFollowUserRepository;

impl FollowUserRepository for InMemoryFollowUserRepository {
    fn create(&self, _follow: FollowUser) -> Result<(), &'static str> {
        todo!()
    }

    fn get_followers(&self, _user_id: &str) -> Result<Vec<User>, &'static str> {
        todo!()
    }

    fn get_following(&self, _user_id: &str) -> Result<Vec<User>, &'static str> {
        todo!()
    }

    fn delete(&self, _follower_id: &str, _following_id: &str) -> Result<(), &'static str> {
        todo!()
    }

    fn is_following(&self, _follower_id: &str, _following_id: &str) -> Result<bool, &'static str> {
        todo!()
    }
}

pub struct InMemoryBookmarkRepository;

impl BookmarkRepository for InMemoryBookmarkRepository {
    fn create(&self, _bookmark: Bookmark) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_user(&self, _user_id: &str) -> Result<Vec<Post>, &'static str> {
        todo!()
    }

    fn delete(&self, _user_id: &str, _post_id: &str) -> Result<(), &'static str> {
        todo!()
    }

    fn is_bookmarked(&self, _user_id: &str, _post_id: &str) -> Result<bool, &'static str> {
        todo!()
    }
}
