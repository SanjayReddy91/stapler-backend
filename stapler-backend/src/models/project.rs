use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use validator_derive::Validate;
use chrono::{DateTime, Utc};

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
    pub difficulty: Difficulty,
}

#[derive(Serialize, Deserialize, Debug, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

#[derive(Serialize, Debug, FromRow)]
pub struct Project {
    pub project_id: String,
    pub project_name: String,
    pub repo_link: String,
    pub description: String,
    pub tags: Vec<String>,
    pub user_id: String,
    pub like_count: i32,
    pub difficulty: Difficulty,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Debug)]
pub struct CreateProjectResponse {
    pub project_id: String,
    pub project_name: String,
    pub repo_link: String,
    pub description: String,
    pub tags: Vec<String>,
    pub user_id: String,
    pub like_count: i32,
    pub difficulty: Difficulty,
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
            like_count: project.like_count,
            difficulty: project.difficulty,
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
    pub like_count: i32,
    pub difficulty: Difficulty,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, Debug, FromRow)]
pub struct ProjectSummary {
    pub project_id: String,
    pub project_name: String,
    pub tags: Vec<String>,
    pub like_count: i32,
    pub difficulty: Difficulty,
    pub repo_link: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ListProjectsRequest {
    #[validate(range(min = 10, max = 100))]
    pub limit: i64,
    pub cursor_created_at: Option<DateTime<Utc>>,
    pub cursor_project_id: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ListProjectsResponse {
    pub projects: Vec<ProjectSummary>,
}

#[derive(Debug)]
pub struct ProjectStatsFromGithub {
    pub project_id: String,
    pub commit_count_30d: i32,
    pub open_issue_count: i32,
    pub good_first_issues_count: i32,
    pub bug_enhancement_issues_count: i32,
    pub unassigned_issues_count: i32,
    pub active_contributors_count_30d: i32,
    pub has_readme: bool,
    pub has_contributing_md: bool,
    pub has_setup_instructions: bool,
    pub days_since_created: i32,
    pub days_since_last_activity: i32,
    pub mentors_backed_count: i32
}

#[derive(Debug)]
pub struct ProjectStats {
    pub project_id: String,
    pub commit_count_30d: i32,
    pub open_issue_count: i32,
    pub good_first_issues_count: i32,
    pub bug_enhancement_issues_count: i32,
    pub unassigned_issues_count: i32,
    pub active_contributors_count_30d: i32,
    pub has_readme: bool,
    pub has_contributing_md: bool,
    pub has_setup_instructions: bool,
    pub days_since_created: i32,
    pub days_since_last_activity: i32,
    pub mentors_backed_count: i32,
    pub freshness_score: f32, // Derived Atrributes
    pub activity_score: f32, // Derived Atrributes
    pub balance_score: f32, // Derived Atrributes
    pub need_score: f32, // Derived Atrributes
    pub clarity_score: f32, // Derived Atrributes
}