use crate::domain::{
    CommentService, Email, Post, PostRepository, PostService, PostStatus, User, UserRepository,
    UserService,
};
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
    fn create_user(
        &self,
        username: String,
        email: Email,
        bio: String,
        avatar_url: String,
    ) -> Result<User, &'static str> {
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

    fn update_user(
        &self,
        id: String,
        username: Option<String>,
        bio: Option<String>,
        avatar_url: Option<String>,
    ) -> Result<User, &'static str> {
        let mut user = self.repository.get_by_id(&id)?.ok_or("user not found")?;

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

pub struct ServerPostService {
    pub repository: Box<dyn PostRepository + Send>,
}

impl ServerPostService {
    pub fn new(repository: Box<dyn PostRepository + Send>) -> Self {
        Self { repository }
    }
}

fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut last_was_dash = false;

    for character in title.trim().chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            last_was_dash = false;
        } else if !last_was_dash && !slug.is_empty() {
            slug.push('-');
            last_was_dash = true;
        }
    }

    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug
    }
}

fn excerpt_from(content: &str) -> String {
    const MAX_EXCERPT_CHARS: usize = 160;

    content
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_EXCERPT_CHARS)
        .collect()
}

impl PostService for ServerPostService {
    fn create_post(
        &self,
        author_id: String,
        title: String,
        content: String,
    ) -> Result<Post, &'static str> {
        if author_id.trim().is_empty() {
            return Err("author is required");
        }
        if title.trim().is_empty() {
            return Err("title is required");
        }

        let now = Utc::now();
        let post = Post {
            id: Uuid::new_v4().to_string(),
            author_id,
            slug: slugify(&title),
            excerpt: excerpt_from(&content),
            title,
            content_raw: content,
            cover_image_url: String::new(),
            status: PostStatus::Draft,
            published_at: None,
            created_at: now,
            updated_at: now,
            clap_count: 0,
            comment_count: 0,
        };

        self.repository.create(post.clone())?;
        Ok(post)
    }

    fn get_post(&self, post_id: &str) -> Result<Option<Post>, &'static str> {
        self.repository.get_by_id(post_id)
    }

    fn get_posts_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str> {
        self.repository.get_by_author(author_id)
    }

    fn update_post(
        &self,
        post_id: String,
        author_id: String,
        title: Option<String>,
        content: Option<String>,
    ) -> Result<Post, &'static str> {
        let mut post = self
            .repository
            .get_by_id(&post_id)?
            .ok_or("post not found")?;

        if post.author_id != author_id {
            return Err("post belongs to another author");
        }

        if let Some(new_title) = title {
            if new_title.trim().is_empty() {
                return Err("title is required");
            }
            post.slug = slugify(&new_title);
            post.title = new_title;
        }

        if let Some(new_content) = content {
            post.excerpt = excerpt_from(&new_content);
            post.content_raw = new_content;
        }

        post.updated_at = Utc::now();
        self.repository.update(post.clone())?;
        Ok(post)
    }

    fn publish_post(&self, post_id: String, author_id: String) -> Result<Post, &'static str> {
        let mut post = self
            .repository
            .get_by_id(&post_id)?
            .ok_or("post not found")?;

        if post.author_id != author_id {
            return Err("post belongs to another author");
        }

        let now = Utc::now();
        post.status = PostStatus::Published;
        post.published_at = Some(now);
        post.updated_at = now;

        self.repository.update(post.clone())?;
        Ok(post)
    }

    fn delete_post(&self, post_id: &str, author_id: &str) -> Result<(), &'static str> {
        let post = self
            .repository
            .get_by_id(post_id)?
            .ok_or("post not found")?;

        if post.author_id != author_id {
            return Err("post belongs to another author");
        }

        self.repository.delete(post_id)
    }
}

pub struct ServerCommentService;

impl CommentService for ServerCommentService {
    fn create_comment(
        &self,
        _user_id: String,
        _post_id: String,
        _content: String,
        _parent_id: Option<String>,
    ) {
        todo!()
    }

    fn delete_comment(&self, _comment_id: String, _user_id: String) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::InMemoryPostRepository;

    fn service() -> ServerPostService {
        ServerPostService::new(Box::new(InMemoryPostRepository::new()))
    }

    #[test]
    fn creates_valid_draft() {
        let service = service();

        let post = service
            .create_post(
                "author-1".to_string(),
                "My First Draft".to_string(),
                "A little beginning.".to_string(),
            )
            .unwrap();

        assert_eq!(post.author_id, "author-1");
        assert_eq!(post.title, "My First Draft");
        assert_eq!(post.slug, "my-first-draft");
        assert_eq!(post.status, PostStatus::Draft);
        assert_eq!(post.published_at, None);
        assert_eq!(post.clap_count, 0);
        assert_eq!(post.comment_count, 0);
    }

    #[test]
    fn updates_title_and_content() {
        let service = service();
        let post = service
            .create_post("author-1".to_string(), "Draft".to_string(), String::new())
            .unwrap();

        let updated = service
            .update_post(
                post.id,
                "author-1".to_string(),
                Some("Better Draft".to_string()),
                Some("A sharper article body.".to_string()),
            )
            .unwrap();

        assert_eq!(updated.title, "Better Draft");
        assert_eq!(updated.slug, "better-draft");
        assert_eq!(updated.content_raw, "A sharper article body.");
        assert_eq!(updated.excerpt, "A sharper article body.");
    }

    #[test]
    fn prevents_wrong_author_updates_and_publication() {
        let service = service();
        let post = service
            .create_post("author-1".to_string(), "Draft".to_string(), String::new())
            .unwrap();

        let update_error = service
            .update_post(
                post.id.clone(),
                "author-2".to_string(),
                Some("Nope".to_string()),
                None,
            )
            .unwrap_err();
        let publish_error = service
            .publish_post(post.id, "author-2".to_string())
            .unwrap_err();

        assert_eq!(update_error, "post belongs to another author");
        assert_eq!(publish_error, "post belongs to another author");
    }

    #[test]
    fn publishes_draft_and_sets_timestamp() {
        let service = service();
        let post = service
            .create_post("author-1".to_string(), "Draft".to_string(), String::new())
            .unwrap();

        let published = service
            .publish_post(post.id, "author-1".to_string())
            .unwrap();

        assert_eq!(published.status, PostStatus::Published);
        assert!(published.published_at.is_some());
    }

    #[test]
    fn deletes_existing_post() {
        let service = service();
        let post = service
            .create_post("author-1".to_string(), "Draft".to_string(), String::new())
            .unwrap();

        service.delete_post(&post.id, "author-1").unwrap();

        assert!(service.get_post(&post.id).unwrap().is_none());
    }
}
