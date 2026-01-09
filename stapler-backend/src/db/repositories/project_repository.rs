use sqlx::PgPool;
use crate::models::project::{Project, ProjectSummary, Difficulty};
use chrono::{DateTime, Utc};

pub struct ProjectRepository;
impl ProjectRepository {
    pub async fn create(pool: &PgPool, project_id: String, user_id: String, project_name: String, repo_link: String, description: String, tags: Vec<String>, difficulty: Difficulty) -> Result<Project, sqlx::Error>
    {
        sqlx::query_as::<_, Project>(
            r#"
            INSERT INTO projects (project_id, user_id, project_name, repo_link, description, tags, difficulty)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING project_id, project_name, repo_link, description, tags, user_id, like_count, difficulty, created_at, updated_at
            "#
        )
        .bind(project_id)
        .bind(user_id)
        .bind(project_name)
        .bind(repo_link)
        .bind(description)
        .bind(tags)
        .bind(difficulty)
        .fetch_one(pool)
        .await
    }

    pub async fn find_by_project_id(pool: &PgPool, project_id: &str) -> Result<Option<Project>, sqlx::Error> {
        let project = sqlx::query_as::<_, Project>(
            r#"
            SELECT project_id, project_name, repo_link, description, tags, user_id, like_count, difficulty, created_at, updated_at
            FROM projects
            WHERE project_id = $1
            "#
        )
        .bind(project_id)
        .fetch_optional(pool)
        .await?;

        Ok(project)
    }

    pub async fn get_projects_page(pool: &PgPool, limit: i64, cursor_created_at: Option<DateTime<Utc>>, cursor_project_id: Option<String>) -> Result<Vec<ProjectSummary>, sqlx::Error> {
        let projects = match (cursor_created_at, cursor_project_id) {
            (Some(created_at), Some(project_id)) => {
                sqlx::query_as::<_,ProjectSummary>(
                    r#"
                    SELECT project_id, project_name, tags, like_count, difficulty, repo_link, created_at
                    FROM projects
                    WHERE (created_at, project_id) < ($1, $2)
                    ORDER BY created_at DESC, project_id DESC
                    LIMIT $3
                    "#,
                )
                .bind(created_at)
                .bind(project_id)
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
            _ => {
                sqlx::query_as::<_,ProjectSummary>(
                    r#"
                    SELECT project_id, project_name, tags, like_count, difficulty, repo_link, created_at
                    FROM projects
                    ORDER BY created_at DESC, project_id DESC
                    LIMIT $1
                    "#,
                )
                .bind(limit)
                .fetch_all(pool)
                .await?
            }
        };
        Ok(projects)
    }

    pub async fn like_project(
        pool: &PgPool,
        user_id: &str,
        project_id: &str,
    ) -> Result<(), sqlx::Error> {
        // Start a transaction
        let mut tx = pool.begin().await?;
        
        // Attempt to insert a like
        let result = sqlx::query(
            r#"
            INSERT INTO project_likes (user_id, project_id)
            VALUES ($1, $2)
            ON CONFLICT (user_id, project_id) DO NOTHING
            "#
        )
        .bind(user_id)
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
        
        let was_inserted = result.rows_affected() > 0;
        
        // If a new like was inserted, increment the project's like count
        if was_inserted {
            sqlx::query(
                "UPDATE projects SET like_count = like_count + 1 WHERE project_id = $1"
            )
            .bind(project_id)
            .execute(&mut *tx)
            .await?;
        }
        
        tx.commit().await?;
        Ok(())
    }

    pub async fn refresh_stats_24h(pool: &PgPool) -> Result<bool, sqlx::Error> {
        let projects: Vec<ProjectSummary> = Self::get_projects_page(pool, 100, None, None).await?;
        for project in projects {
            let repo_link = project.repo_link;
            // Placeholder for actual GitHub API call to fetch stats
            // Use octacrab to interact with GitHub API
            // need all the belo stats:

            // commit_count_30d INTEGER DEFAULT 0 NOT NULL,
            // open_issue_count INTEGER DEFAULT 0 NOT NULL,
            // good_first_issues_count INTEGER DEFAULT 0 NOT NULL,
            // bug_enhancement_issues_count INTEGER DEFAULT 0 NOT NULL,
            // unassigned_issues_count INTEGER DEFAULT 0 NOT NULL,
            // active_contributors_count_30d INTEGER DEFAULT 0 NOT NULL,
            // has_readme BOOLEAN DEFAULT FALSE NOT NULL,
            // has_contributing_md BOOLEAN DEFAULT FALSE NOT NULL,
            // has_setup_instructions BOOLEAN DEFAULT FALSE NOT NULL,
            // days_since_created INTEGER DEFAULT 0 NOT NULL, -- Default value should be 1971 to not game system if not inserted
            // days_since_last_activity INTEGER DEFAULT 0 NOT NULL, -- Default value should be 1971 to not game system if no activity yet
            // mentors_backed_count INTEGER DEFAULT 0 NOT NULL,
            // mentor_activity_30d BOOLEAN DEFAULT FALSE NOT NULL,
            // updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
        }
        Ok(true)
    }
}