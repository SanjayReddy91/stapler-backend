use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator_derive::Validate;
use chrono::{DateTime, Utc};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateIdeaRequest {
    #[validate(length(min = 3, max = 100))]
    pub summary: String,
    #[validate(length(min = 3, max = 1000))]
    pub description: String,
    #[validate(length(min = 1, max = 10))]
    pub tags: Vec<String>,
}

#[derive(
    Serialize,
    Deserialize, // CHANGE: Added Deserialize to allow receiving IdeaState in requests
    Debug,
    sqlx::Type,
    PartialEq,   // CHANGE: Added PartialEq for equality comparisons (e.g., state == Open)
    Eq,          // CHANGE: Added Eq to satisfy standard equality traits
)]
// CHANGE: Added rename_all = "snake_case". 
// This ensures variants like InProgress map to "in_progress" in the DB/JSON.
#[sqlx(type_name = "TEXT", rename_all = "snake_case")] 
pub enum IdeaState {
    Open,        // CHANGE: Renamed from 'Proposed' to 'Open'
    InProgress,
    Completed,   // CHANGE: Added a new 'Completed' state
}

#[derive(Serialize, Debug, FromRow)]
pub struct Idea {
    pub idea_id: String,
    pub summary: String,
    pub description: String,
    pub tags: Vec<String>,
    pub state: IdeaState,
    pub linked_project_id: Option<String>,
    pub user_id: String,
    pub like_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Debug)]
pub struct CreateIdeaResponse {
    pub idea_id: String,
    pub summary: String,
    pub description: String,
    pub tags: Vec<String>,
    pub state: IdeaState,
    pub user_id: String,
    pub like_count: i32,
}

impl From<Idea> for CreateIdeaResponse {
    fn from(idea: Idea) -> Self {
        CreateIdeaResponse {
            idea_id: idea.idea_id,
            summary: idea.summary,
            description: idea.description,
            tags: idea.tags,
            state: idea.state,
            user_id: idea.user_id,
            like_count: idea.like_count,
        }
    }
}

#[derive(Serialize, Debug)]
pub struct GetIdeaResponse {
    pub idea_id: String,
    pub summary: String,
    pub description: String,
    pub tags: Vec<String>,
    pub state: IdeaState,
    pub linked_project_id: Option<String>,
    pub user_id: String,
    pub like_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Debug, FromRow)]
pub struct IdeaSummary {
    pub idea_id: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub state: IdeaState,
    pub like_count: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListIdeasRequest {
    #[validate(range(min = 10, max = 100))]
    pub limit: i64,
    pub cursor_created_at: Option<DateTime<Utc>>,
    pub cursor_idea_id: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ListIdeasResponse {
    pub ideas: Vec<IdeaSummary>,
}