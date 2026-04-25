use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// --- Value Objects ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    pub fn new(value: &str) -> Result<Self, &'static str> {
        let v = value.trim();
        if v.contains('@') && v.len() >= 3 {
            Ok(Self(v.to_string()))
        } else {
            Err("invalid email address")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// --- Enums ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostStatus {
    Draft,
    Published,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClapTarget {
    Post,
    Comment,
}

// --- Entities ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: Email,
    pub bio: String,
    pub avatar_url: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub author_id: String,
    pub title: String,
    pub slug: String,
    pub content_raw: String,
    pub excerpt: String,
    pub cover_image_url: String,
    pub status: PostStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub clap_count: u64,
    pub comment_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub slug: String,
}

/// Junction between Post and Tag — enforces uniqueness via the pair (post_id, tag_id).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostTag {
    pub post_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub user_id: String,
    pub parent_id: Option<String>,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub clap_count: u64,
}

/// target_type + target_id replace the old union of optional fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clap {
    pub id: String,
    pub user_id: String,
    pub target_type: ClapTarget,
    pub target_id: String,
    pub created_at: DateTime<Utc>,
}

/// Uniqueness: (follower_id, following_id) must be unique at the DB level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FollowUser {
    pub id: String,
    pub follower_id: String,
    pub following_id: String,
    pub created_at: DateTime<Utc>,
}

/// Uniqueness: (user_id, post_id) must be unique at the DB level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub user_id: String,
    pub post_id: String,
    pub created_at: DateTime<Utc>,
}
