use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator_derive::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateIdeaRequest {
    #[validate(length(min = 3, max = 100))]
    pub summary: String,
    #[validate(length(min = 3, max = 1000))]
    pub description: String,
    #[validate(length(min = 1, max = 10))]
    pub tags: Vec<String>,
}

#[derive(Serialize, Debug, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum IdeaState {
    Proposed,
    InProgress,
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
}

#[derive(Serialize, Debug)]
pub struct CreateIdeaResponse {
    pub idea_id: String,
    pub summary: String,
    pub description: String,
    pub tags: Vec<String>,
    pub state: IdeaState,
    pub user_id: String,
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
}