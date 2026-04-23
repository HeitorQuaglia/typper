use crate::domain::{Post, User, Comment, Tag, PostTag, Clap, FollowUser, Bookmark, Email, UserRepository, PostRepository, CommentRepository, TagRepository, PostTagRepository, ClapRepository, FollowUserRepository, BookmarkRepository};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::Arc;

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
        let mut store = self.store.lock().unwrap();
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

pub struct InMemoryPostRepository;

impl PostRepository for InMemoryPostRepository {
    fn create(&self, _post: Post) -> Result<(), &'static str> {
        todo!()
    }

    fn get_by_id(&self, _id: &str) -> Result<Option<Post>, &'static str> {
        todo!()
    }

    fn get_by_slug(&self, _slug: &str) -> Result<Option<Post>, &'static str> {
        todo!()
    }

    fn get_by_author(&self, _author_id: &str) -> Result<Vec<Post>, &'static str> {
        todo!()
    }

    fn update(&self, _post: Post) -> Result<(), &'static str> {
        todo!()
    }

    fn delete(&self, _id: &str) -> Result<(), &'static str> {
        todo!()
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

    fn get_by_user_and_target(&self, _user_id: &str, _target_id: &str) -> Result<Option<Clap>, &'static str> {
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
