use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator_derive::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateProjectRequest {
    #[validate(length(min = 3, max = 100))]
    pub project_name: String,
    #[validate(length(min = 3, max = 200))]
    pub repo_link: String,
    #[validate(length(min = 50, max = 2000))]
    pub description: String,
    #[validate(length(min = 1, max = 10))]
    pub tags: Vec<String>,
}

#[derive(Serialize, Debug, FromRow)]
pub struct Project {
    pub project_id: String,
    pub project_name: String,
    pub repo_link: String,
    pub description: String,
    pub tags: Vec<String>,
    pub user_id: String,
}

#[derive(Serialize, Debug)]
pub struct CreateProjectResponse {
    pub project_id: String,
    pub project_name: String,
    pub repo_link: String,
    pub description: String,
    pub tags: Vec<String>,
    pub user_id: String,
}

impl From<Project> for CreateProjectResponse {
    fn from(project: Project) -> Self {
        CreateProjectResponse {
            project_id: project.project_id,
            project_name: project.project_name,
            repo_link: project.repo_link,
            description: project.description,
            tags: project.tags,
            user_id: project.user_id,
        }
    }
}

#[derive(Serialize, Debug)]
pub struct GetProjectResponse {
    pub project_id: String,
    pub project_name: String,
    pub repo_link: String,
    pub description: String,
    pub tags: Vec<String>,
    pub user_id: String,
}