use crate::models::project::{Difficulty, Project, ProjectStatsFromGithub, ProjectSummary};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub struct ProjectRepository;
impl ProjectRepository {
    pub async fn create(
        pool: &PgPool,
        project_id: String,
        user_id: String,
        project_name: String,
        repo_link: String,
        description: String,
        tags: Vec<String>,
        difficulty: Difficulty,
    ) -> Result<Project, sqlx::Error> {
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

    pub async fn find_by_project_id(
        pool: &PgPool,
        project_id: &str,
    ) -> Result<Option<Project>, sqlx::Error> {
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

    pub async fn get_projects_page(
        pool: &PgPool,
        limit: i64,
        cursor_created_at: Option<DateTime<Utc>>,
        cursor_project_id: Option<String>,
    ) -> Result<Vec<ProjectSummary>, sqlx::Error> {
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
            "#,
        )
        .bind(user_id)
        .bind(project_id)
        .execute(&mut *tx)
        .await?;

        let was_inserted = result.rows_affected() > 0;

        // If a new like was inserted, increment the project's like count
        if was_inserted {
            sqlx::query("UPDATE projects SET like_count = like_count + 1 WHERE project_id = $1")
                .bind(project_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    ///
    /// TODO: Is calculation of dervied attributes here a good idea?
    /// Or should we continue with calculation at repo level and just insert here.
    pub async fn insert_project_stats(
        pool: &PgPool,
        project_stats: Vec<ProjectStatsFromGithub>,
    ) -> Result<Option<Vec<ProjectStatsFromGithub>>, sqlx::Error> {
        let mut failed_inserts: Vec<ProjectStatsFromGithub> = vec![];

        // Start a transaction
        let mut tx = pool.begin().await?;

        for project in project_stats {
            // insert each
            let result = sqlx::query(
                r#"
                INSERT INTO project_stats (
                    project_id, 
                    commit_count_30d, 
                    open_issue_count, 
                    good_first_issues_count, 
                    bug_enhancement_issues_count, 
                    unassigned_issues_count, 
                    active_contributors_count_30d, 
                    has_readme, 
                    has_contributing_md, 
                    has_setup_instructions, 
                    days_since_created, 
                    days_since_last_activity, 
                    mentors_backed_count, 
                    freshness_score, 
                    activity_score, 
                    balance_score, 
                    need_score, 
                    clarity_score
                )
                VALUES (
                    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18
                )
                ON CONFLICT (project_id)
                DO UPDATE SET
                    commit_count_30d = EXCLUDED.commit_count_30d,
                    open_issue_count = EXCLUDED.open_issue_count,
                    good_first_issues_count = EXCLUDED.good_first_issues_count,
                    bug_enhancement_issues_count = EXCLUDED.bug_enhancement_issues_count,
                    unassigned_issues_count = EXCLUDED.unassigned_issues_count,
                    active_contributors_count_30d = EXCLUDED.active_contributors_count_30d,
                    has_readme = EXCLUDED.has_readme,
                    has_contributing_md = EXCLUDED.has_contributing_md,
                    has_setup_instructions = EXCLUDED.has_setup_instructions,
                    days_since_created = EXCLUDED.days_since_created,
                    days_since_last_activity = EXCLUDED.days_since_last_activity,
                    mentors_backed_count = EXCLUDED.mentors_backed_count,
                    freshness_score = EXCLUDED.freshness_score,
                    activity_score = EXCLUDED.activity_score,
                    balance_score = EXCLUDED.balance_score,
                    need_score = EXCLUDED.need_score,
                    clarity_score = EXCLUDED.clarity_score,
                    updated_at = CURRENT_TIMESTAMP
                "#,
            )
            .bind(project.project_id.clone())
            .bind(project.commit_count_30d)
            .bind(project.open_issue_count)
            .bind(project.good_first_issues_count)
            .bind(project.bug_enhancement_issues_count)
            .bind(project.unassigned_issues_count)
            .bind(project.active_contributors_count_30d)
            .bind(project.has_readme)
            .bind(project.has_contributing_md)
            .bind(project.has_setup_instructions)
            .bind(project.days_since_created)
            .bind(project.days_since_last_activity)
            .bind(project.mentors_backed_count)
            .bind(project.freshness_score)
            .bind(project.activity_score)
            .bind(project.balance_score)
            .bind(project.need_score)
            .bind(project.clarity_score)
            .execute(&mut *tx)
            .await
            .map(|res| res.rows_affected())
            .unwrap_or(0);

            // If failed insert in failed rows and retry later.
            if result == 0 {
                failed_inserts.push(ProjectStatsFromGithub {
                    project_id: project.project_id,
                    commit_count_30d: project.commit_count_30d,
                    open_issue_count: project.open_issue_count,
                    good_first_issues_count: project.good_first_issues_count,
                    bug_enhancement_issues_count: project.bug_enhancement_issues_count,
                    unassigned_issues_count: project.unassigned_issues_count,
                    active_contributors_count_30d: project.active_contributors_count_30d,
                    has_readme: project.has_readme,
                    has_contributing_md: project.has_contributing_md,
                    has_setup_instructions: project.has_setup_instructions,
                    days_since_created: project.days_since_created,
                    days_since_last_activity: project.days_since_last_activity,
                    mentors_backed_count: project.mentors_backed_count,
                    freshness_score: project.freshness_score,
                    activity_score: project.activity_score,
                    balance_score: project.balance_score,
                    need_score: project.need_score,
                    clarity_score: project.clarity_score,
                });
            }
        }
        //commit()
        let _ = tx
            .commit()
            .await
            .map_err(|e| tracing::error!("Error in inserting project stats: {}", e));
        if failed_inserts.len() > 0 {
            return Ok(Some(failed_inserts));
        }
        Ok(None)
    }
}
