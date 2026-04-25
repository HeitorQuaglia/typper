use crate::domain::{
    Bookmark, BookmarkRepository, Clap, ClapRepository, Comment, CommentRepository, Email,
    FollowUser, FollowUserRepository, Post, PostRepository, PostTag, PostTagRepository, Tag,
    TagRepository, User, UserRepository,
};
use chrono::{DateTime, Utc};
use postgres::{Client, NoTls, Row};
use std::convert::TryFrom;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;

#[derive(Clone)]
pub struct PgConnection {
    client: Arc<Mutex<Client>>,
}

impl PgConnection {
    pub fn connect(database_url: &str) -> Result<Self, &'static str> {
        let client =
            Client::connect(database_url, NoTls).map_err(|_| "failed to connect to postgres")?;
        Ok(Self {
            client: Arc::new(Mutex::new(client)),
        })
    }

    fn client(&self) -> MutexGuard<'_, Client> {
        self.client.lock().unwrap()
    }
}

fn map_db_err(_: postgres::Error) -> &'static str {
    "database operation failed"
}

fn to_u64(value: i64) -> Result<u64, &'static str> {
    u64::try_from(value).map_err(|_| "invalid numeric value from database")
}

fn parse_post_status(value: &str) -> Result<crate::domain::PostStatus, &'static str> {
    match value {
        "draft" => Ok(crate::domain::PostStatus::Draft),
        "published" => Ok(crate::domain::PostStatus::Published),
        _ => Err("invalid post status in database"),
    }
}

fn format_post_status(value: &crate::domain::PostStatus) -> &'static str {
    match value {
        crate::domain::PostStatus::Draft => "draft",
        crate::domain::PostStatus::Published => "published",
    }
}

fn parse_clap_target(value: &str) -> Result<crate::domain::ClapTarget, &'static str> {
    match value {
        "post" => Ok(crate::domain::ClapTarget::Post),
        "comment" => Ok(crate::domain::ClapTarget::Comment),
        _ => Err("invalid clap target type in database"),
    }
}

fn format_clap_target(value: &crate::domain::ClapTarget) -> &'static str {
    match value {
        crate::domain::ClapTarget::Post => "post",
        crate::domain::ClapTarget::Comment => "comment",
    }
}

fn row_to_user(row: &Row) -> Result<User, &'static str> {
    Ok(User {
        id: row.get("id"),
        username: row.get("username"),
        email: Email::new(row.get::<_, String>("email").as_str())?,
        bio: row.get("bio"),
        avatar_url: row.get("avatar_url"),
        created_at: row.get("created_at"),
    })
}

fn row_to_post(row: &Row) -> Result<Post, &'static str> {
    Ok(Post {
        id: row.get("id"),
        author_id: row.get("author_id"),
        title: row.get("title"),
        slug: row.get("slug"),
        content_raw: row.get("content_raw"),
        excerpt: row.get("excerpt"),
        cover_image_url: row.get("cover_image_url"),
        status: parse_post_status(row.get::<_, String>("status").as_str())?,
        published_at: row.get::<_, Option<DateTime<Utc>>>("published_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        clap_count: to_u64(row.get("clap_count"))?,
        comment_count: to_u64(row.get("comment_count"))?,
    })
}

fn row_to_comment(row: &Row) -> Result<Comment, &'static str> {
    Ok(Comment {
        id: row.get("id"),
        post_id: row.get("post_id"),
        user_id: row.get("user_id"),
        parent_id: row.get("parent_id"),
        content: row.get("content"),
        created_at: row.get("created_at"),
        clap_count: to_u64(row.get("clap_count"))?,
    })
}

fn row_to_tag(row: &Row) -> Tag {
    Tag {
        id: row.get("id"),
        name: row.get("name"),
        slug: row.get("slug"),
    }
}

fn row_to_clap(row: &Row) -> Result<Clap, &'static str> {
    Ok(Clap {
        id: row.get("id"),
        user_id: row.get("user_id"),
        target_type: parse_clap_target(row.get::<_, String>("target_type").as_str())?,
        target_id: row.get("target_id"),
        created_at: row.get("created_at"),
    })
}

#[derive(Clone)]
pub struct PgUserRepository {
    db: PgConnection,
}

impl PgUserRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl UserRepository for PgUserRepository {
    fn create(&self, user: User) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO users (id, username, email, bio, avatar_url, created_at) VALUES ($1, $2, $3, $4, $5, $6)",
                &[&user.id, &user.username, &user.email.as_str(), &user.bio, &user.avatar_url, &user.created_at],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<User>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt(
                "SELECT id, username, email, bio, avatar_url, created_at FROM users WHERE id = $1",
                &[&id],
            )
            .map_err(map_db_err)?;
        row.map(|row| row_to_user(&row)).transpose()
    }

    fn get_by_email(&self, email: &Email) -> Result<Option<User>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt(
                "SELECT id, username, email, bio, avatar_url, created_at FROM users WHERE email = $1",
                &[&email.as_str()],
            )
            .map_err(map_db_err)?;
        row.map(|row| row_to_user(&row)).transpose()
    }

    fn update(&self, user: User) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "UPDATE users SET username = $2, email = $3, bio = $4, avatar_url = $5 WHERE id = $1",
                &[&user.id, &user.username, &user.email.as_str(), &user.bio, &user.avatar_url],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("user not found");
        }
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute("DELETE FROM users WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("user not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct PgPostRepository {
    db: PgConnection,
}

impl PgPostRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl PostRepository for PgPostRepository {
    fn create(&self, post: Post) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO posts (id, author_id, title, slug, content_raw, excerpt, cover_image_url, status, published_at, created_at, updated_at, clap_count, comment_count)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
                &[&post.id, &post.author_id, &post.title, &post.slug, &post.content_raw, &post.excerpt, &post.cover_image_url, &format_post_status(&post.status), &post.published_at, &post.created_at, &post.updated_at, &(post.clap_count as i64), &(post.comment_count as i64)],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Post>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt("SELECT * FROM posts WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        row.map(|row| row_to_post(&row)).transpose()
    }

    fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt("SELECT * FROM posts WHERE slug = $1", &[&slug])
            .map_err(map_db_err)?;
        row.map(|row| row_to_post(&row)).transpose()
    }

    fn get_by_author(&self, author_id: &str) -> Result<Vec<Post>, &'static str> {
        self.db
            .client()
            .query(
                "SELECT * FROM posts WHERE author_id = $1 ORDER BY created_at DESC",
                &[&author_id],
            )
            .map_err(map_db_err)?
            .iter()
            .map(row_to_post)
            .collect()
    }

    fn update(&self, post: Post) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "UPDATE posts
                 SET author_id = $2, title = $3, slug = $4, content_raw = $5, excerpt = $6, cover_image_url = $7, status = $8,
                     published_at = $9, created_at = $10, updated_at = $11, clap_count = $12, comment_count = $13
                 WHERE id = $1",
                &[&post.id, &post.author_id, &post.title, &post.slug, &post.content_raw, &post.excerpt, &post.cover_image_url, &format_post_status(&post.status), &post.published_at, &post.created_at, &post.updated_at, &(post.clap_count as i64), &(post.comment_count as i64)],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("post not found");
        }
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute("DELETE FROM posts WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("post not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct PgCommentRepository {
    db: PgConnection,
}

impl PgCommentRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl CommentRepository for PgCommentRepository {
    fn create(&self, comment: Comment) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO comments (id, post_id, user_id, parent_id, content, created_at, clap_count)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                &[&comment.id, &comment.post_id, &comment.user_id, &comment.parent_id, &comment.content, &comment.created_at, &(comment.clap_count as i64)],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Comment>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt("SELECT * FROM comments WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        row.map(|row| row_to_comment(&row)).transpose()
    }

    fn get_by_post(&self, post_id: &str) -> Result<Vec<Comment>, &'static str> {
        self.db
            .client()
            .query(
                "SELECT * FROM comments WHERE post_id = $1 ORDER BY created_at ASC",
                &[&post_id],
            )
            .map_err(map_db_err)?
            .iter()
            .map(row_to_comment)
            .collect()
    }

    fn update(&self, comment: Comment) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "UPDATE comments SET post_id = $2, user_id = $3, parent_id = $4, content = $5, created_at = $6, clap_count = $7 WHERE id = $1",
                &[&comment.id, &comment.post_id, &comment.user_id, &comment.parent_id, &comment.content, &comment.created_at, &(comment.clap_count as i64)],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("comment not found");
        }
        Ok(())
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute("DELETE FROM comments WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("comment not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct PgTagRepository {
    db: PgConnection,
}

impl PgTagRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl TagRepository for PgTagRepository {
    fn create(&self, tag: Tag) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO tags (id, name, slug) VALUES ($1, $2, $3)",
                &[&tag.id, &tag.name, &tag.slug],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_id(&self, id: &str) -> Result<Option<Tag>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt("SELECT id, name, slug FROM tags WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        Ok(row.map(|row| row_to_tag(&row)))
    }

    fn get_by_slug(&self, slug: &str) -> Result<Option<Tag>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt("SELECT id, name, slug FROM tags WHERE slug = $1", &[&slug])
            .map_err(map_db_err)?;
        Ok(row.map(|row| row_to_tag(&row)))
    }
}

#[derive(Clone)]
pub struct PgPostTagRepository {
    db: PgConnection,
}

impl PgPostTagRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl PostTagRepository for PgPostTagRepository {
    fn create(&self, post_tag: PostTag) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO post_tags (post_id, tag_id) VALUES ($1, $2)",
                &[&post_tag.post_id, &post_tag.tag_id],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_post(&self, post_id: &str) -> Result<Vec<Tag>, &'static str> {
        let rows = self
            .db
            .client()
            .query(
                "SELECT t.id, t.name, t.slug
                 FROM post_tags pt
                 INNER JOIN tags t ON t.id = pt.tag_id
                 WHERE pt.post_id = $1
                 ORDER BY t.name ASC",
                &[&post_id],
            )
            .map_err(map_db_err)?;
        Ok(rows.iter().map(row_to_tag).collect())
    }

    fn delete(&self, post_id: &str, tag_id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "DELETE FROM post_tags WHERE post_id = $1 AND tag_id = $2",
                &[&post_id, &tag_id],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("post tag not found");
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct PgClapRepository {
    db: PgConnection,
}

impl PgClapRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl ClapRepository for PgClapRepository {
    fn create(&self, clap: Clap) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO claps (id, user_id, target_type, target_id, created_at) VALUES ($1, $2, $3, $4, $5)",
                &[&clap.id, &clap.user_id, &format_clap_target(&clap.target_type), &clap.target_id, &clap.created_at],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_user_and_target(
        &self,
        user_id: &str,
        target_id: &str,
    ) -> Result<Option<Clap>, &'static str> {
        let row = self
            .db
            .client()
            .query_opt(
                "SELECT id, user_id, target_type, target_id, created_at FROM claps WHERE user_id = $1 AND target_id = $2",
                &[&user_id, &target_id],
            )
            .map_err(map_db_err)?;
        row.map(|row| row_to_clap(&row)).transpose()
    }

    fn delete(&self, id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute("DELETE FROM claps WHERE id = $1", &[&id])
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("clap not found");
        }
        Ok(())
    }

    fn count_by_target(&self, target_id: &str) -> Result<u64, &'static str> {
        let count: i64 = self
            .db
            .client()
            .query_one("SELECT COUNT(*) FROM claps WHERE target_id = $1", &[&target_id])
            .map_err(map_db_err)?
            .get(0);
        to_u64(count)
    }
}

#[derive(Clone)]
pub struct PgFollowUserRepository {
    db: PgConnection,
}

impl PgFollowUserRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl FollowUserRepository for PgFollowUserRepository {
    fn create(&self, follow: FollowUser) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO follow_users (id, follower_id, following_id, created_at) VALUES ($1, $2, $3, $4)",
                &[&follow.id, &follow.follower_id, &follow.following_id, &follow.created_at],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_followers(&self, user_id: &str) -> Result<Vec<User>, &'static str> {
        self.db
            .client()
            .query(
                "SELECT u.id, u.username, u.email, u.bio, u.avatar_url, u.created_at
                 FROM follow_users f
                 INNER JOIN users u ON u.id = f.follower_id
                 WHERE f.following_id = $1
                 ORDER BY f.created_at DESC",
                &[&user_id],
            )
            .map_err(map_db_err)?
            .iter()
            .map(row_to_user)
            .collect()
    }

    fn get_following(&self, user_id: &str) -> Result<Vec<User>, &'static str> {
        self.db
            .client()
            .query(
                "SELECT u.id, u.username, u.email, u.bio, u.avatar_url, u.created_at
                 FROM follow_users f
                 INNER JOIN users u ON u.id = f.following_id
                 WHERE f.follower_id = $1
                 ORDER BY f.created_at DESC",
                &[&user_id],
            )
            .map_err(map_db_err)?
            .iter()
            .map(row_to_user)
            .collect()
    }

    fn delete(&self, follower_id: &str, following_id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "DELETE FROM follow_users WHERE follower_id = $1 AND following_id = $2",
                &[&follower_id, &following_id],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("follow not found");
        }
        Ok(())
    }

    fn is_following(&self, follower_id: &str, following_id: &str) -> Result<bool, &'static str> {
        let exists = self
            .db
            .client()
            .query_opt(
                "SELECT 1 FROM follow_users WHERE follower_id = $1 AND following_id = $2",
                &[&follower_id, &following_id],
            )
            .map_err(map_db_err)?
            .is_some();
        Ok(exists)
    }
}

#[derive(Clone)]
pub struct PgBookmarkRepository {
    db: PgConnection,
}

impl PgBookmarkRepository {
    pub fn new(db: PgConnection) -> Self {
        Self { db }
    }
}

impl BookmarkRepository for PgBookmarkRepository {
    fn create(&self, bookmark: Bookmark) -> Result<(), &'static str> {
        self.db
            .client()
            .execute(
                "INSERT INTO bookmarks (id, user_id, post_id, created_at) VALUES ($1, $2, $3, $4)",
                &[&bookmark.id, &bookmark.user_id, &bookmark.post_id, &bookmark.created_at],
            )
            .map_err(map_db_err)?;
        Ok(())
    }

    fn get_by_user(&self, user_id: &str) -> Result<Vec<Post>, &'static str> {
        self.db
            .client()
            .query(
                "SELECT p.*
                 FROM bookmarks b
                 INNER JOIN posts p ON p.id = b.post_id
                 WHERE b.user_id = $1
                 ORDER BY b.created_at DESC",
                &[&user_id],
            )
            .map_err(map_db_err)?
            .iter()
            .map(row_to_post)
            .collect()
    }

    fn delete(&self, user_id: &str, post_id: &str) -> Result<(), &'static str> {
        let affected = self
            .db
            .client()
            .execute(
                "DELETE FROM bookmarks WHERE user_id = $1 AND post_id = $2",
                &[&user_id, &post_id],
            )
            .map_err(map_db_err)?;
        if affected == 0 {
            return Err("bookmark not found");
        }
        Ok(())
    }

    fn is_bookmarked(&self, user_id: &str, post_id: &str) -> Result<bool, &'static str> {
        let exists = self
            .db
            .client()
            .query_opt(
                "SELECT 1 FROM bookmarks WHERE user_id = $1 AND post_id = $2",
                &[&user_id, &post_id],
            )
            .map_err(map_db_err)?
            .is_some();
        Ok(exists)
    }
}
