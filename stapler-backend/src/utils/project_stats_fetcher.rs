use crate::models::project::{ProjectStatsFromGithub, ProjectSummary};
use crate::utils::url_checker::extract_github_owner_repo;
use chrono::{DateTime, Duration, Utc};
use octocrab::{Octocrab, params::State};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::{sync::Semaphore, task::JoinSet};
use tracing::error;

pub async fn fetch_project_stats_paralelly(
    projects: Vec<ProjectSummary>,
    token: &str,
    max_concurrent: usize,
) -> octocrab::Result<Vec<ProjectStatsFromGithub>> {
    // Call fetch_project_stats paralelly
    let semaphore = Arc::new(Semaphore::new(max_concurrent));
    let mut tasks = JoinSet::new();

    for project in projects {
        let sem_clone = Arc::clone(&semaphore);
        let project = project.clone();
        let token = token.to_string();

        tasks.spawn(async move {
            // Acquire semaphore permit
            let _permit = sem_clone.acquire().await.unwrap();

            match extract_github_owner_repo(&project.repo_link) {
                Some((owner, repo)) => {
                    match fetch_project_stats(
                        owner,
                        repo,
                        &project.project_id,
                        project.created_at,
                        &token,
                    )
                    .await
                    {
                        Ok(stats) => Some(stats),
                        Err(e) => {
                            error!("Failed to fetch stats for {}/{}: {}", owner, repo, e);
                            None
                        }
                    }
                }
                None => {
                    error!(
                        "Invalid GitHub URL for project {}: {}",
                        project.project_id, project.repo_link
                    );
                    None
                }
            }
            // Permit is automatically released when _permit is dropped
        });
    }

    let mut project_stats = Vec::new();

    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Some(stats)) => project_stats.push(stats),
            Ok(None) => {}
            Err(e) => {
                error!("Task panicked: {}", e);
            }
        }
    }

    Ok(project_stats)
}

async fn fetch_project_stats(
    owner: &str,
    repo_name: &str,
    project_id: &str,
    created_at: DateTime<Utc>,
    token: &str,
) -> octocrab::Result<ProjectStatsFromGithub> {
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    let stats =
        fetch_project_stats_internal(octocrab, owner, repo_name, project_id, created_at).await?;

    Ok(stats)
}

///
/// This operation can be paralellised
/// 9 API calls per project
/// Should target 500 projects stats update per hour. (Ideally 550 possible)
///
/// TODO: Need back off and retry strategy if for any project fetching fails. *****
async fn fetch_project_stats_internal(
    octocrab: Octocrab,
    owner: &str,
    repo_name: &str,
    project_id: &str,
    created_at: DateTime<Utc>,
) -> Result<ProjectStatsFromGithub, octocrab::Error> {
    use futures::join;

    // Launch major API calls concurrently and handle errors per-call
    let (
        open_issues_res,
        good_first_issues_res,
        bug_issues_res,
        enhancement_issues_res,
        unassigned_count_res,
        commit_info_res,
        beginner_info,
        last_activity_at_res,
    ) = join!(
        count_issues(&octocrab, owner, repo_name, State::Open, None),
        count_issues(
            &octocrab,
            owner,
            repo_name,
            State::Open,
            Some("good first issue")
        ),
        count_issues(&octocrab, owner, repo_name, State::Open, Some("bug")),
        count_issues(
            &octocrab,
            owner,
            repo_name,
            State::Open,
            Some("enhancement")
        ),
        count_unassigned_issues(&octocrab, owner, repo_name),
        get_commits_and_contributors_last_30_days(&octocrab, owner, repo_name),
        check_documentation_files(&octocrab, owner, repo_name),
        last_activity_at(&octocrab, owner, repo_name)
    );

    // Helper for error code extraction and short-circuit on 4xx/unauthorized/rate limit
    fn is_hard_stop(err: &octocrab::Error) -> bool {
        use octocrab::Error;
        match err {
            Error::GitHub { source, .. } => {
                let code = source.status_code.as_u16();
                code == 401 || code == 403 || code == 429
            }
            _ => false,
        }
    }

    // Handle open issues
    let open_issues_count = match open_issues_res {
        Ok(count) => count,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: open issues 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch open issues: {}", e);
            0
        }
    };

    // Handle good first issues
    let good_first_issues_count = match good_first_issues_res {
        Ok(count) => count,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: good first issues 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch good first issues: {}", e);
            0
        }
    };

    // Handle bug issues
    let bug_issues_count = match bug_issues_res {
        Ok(count) => count,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: bug issues 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch bug issues: {}", e);
            0
        }
    };

    // Handle enhancement issues
    let enhancement_issues_count = match enhancement_issues_res {
        Ok(count) => count,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: enhancement issues 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch enhancement issues: {}", e);
            0
        }
    };

    // Handle unassigned issues
    let unassigned_count = match unassigned_count_res {
        Ok(count) => count,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: unassigned issues 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch unassigned issues: {}", e);
            0
        }
    };

    // Handle commit info
    let commit_info = match commit_info_res {
        Ok(info) => info,
        Err(e) => {
            if is_hard_stop(&e) {
                error!("Critical: commit info 4xx error: {}", e);
                return Err(e);
            }
            error!("Failed to fetch commit info: {}", e);
            (0, 0)
        }
    };

    let (has_readme, has_contributing_md, has_setup_instructions) = beginner_info;

    // last_activity_at is not fallible, always returns
    let last_activity_at = last_activity_at_res;
    let last_activity_diff = Utc::now() - last_activity_at;
    let created_diff = Utc::now() - created_at;

    let freshness_score = (-created_diff.num_days() as f32 / 14.0).exp();
    let activity_score = 0.6 * (-last_activity_diff.num_days() as f32 / 7.0).exp()
        + 0.4 * (commit_info.0 as f32 / (5.0 * (commit_info.1 as f32) + 1.0)).tanh();
    let balance_score = 1.0 / (commit_info.1 as f32 + 1.0);
    let need_score = unassigned_count as f32 * activity_score;
    let mut clarity_score = 0.0;

    //readme
    if has_readme {
        clarity_score += 0.4;
    }
    //contriubuting md
    if has_contributing_md {
        clarity_score += 0.3;
    }
    //instructions setup
    if has_setup_instructions {
        clarity_score += 0.3;
    }

    let stats = ProjectStatsFromGithub {
        project_id: project_id.to_string(),
        commit_count_30d: commit_info.0,
        open_issue_count: open_issues_count,
        good_first_issues_count: good_first_issues_count,
        bug_enhancement_issues_count: bug_issues_count + enhancement_issues_count,
        unassigned_issues_count: unassigned_count,
        active_contributors_count_30d: commit_info.1,
        has_readme,
        has_contributing_md,
        has_setup_instructions,
        days_since_created: created_diff.num_days() as i32,
        days_since_last_activity: last_activity_diff.num_days() as i32,
        mentors_backed_count: 0i32, // Change to actual value when mentors part is implemented
        freshness_score,
        activity_score,
        balance_score,
        need_score,
        clarity_score,
    };

    Ok(stats)
}

async fn count_issues(
    octocrab: &Octocrab,
    owner: &str,
    repo: &str,
    state: State,
    label: Option<&str>,
) -> Result<i32, octocrab::Error> {
    let issues = octocrab.issues(owner, repo);

    let builder = issues.list().state(state).per_page(100);

    let issues_page = match label {
        Some(label_name) => {
            let labels = vec![label_name.to_string()];
            builder.labels(&labels).send().await?
        }
        None => builder.send().await?,
    };

    let count = issues_page.items.len() as i32;
    Ok(count)
}

async fn count_unassigned_issues(
    octocrab: &Octocrab,
    owner: &str,
    repo: &str,
) -> Result<i32, octocrab::Error> {
    let issues_page = octocrab
        .issues(owner, repo)
        .list()
        .state(State::Open)
        .per_page(100)
        .send()
        .await?;

    // Filter for unassigned issues
    let unassigned = issues_page
        .items
        .iter()
        .filter(|issue| issue.assignees.is_empty())
        .count() as i32;

    Ok(unassigned)
}

async fn check_documentation_files(
    octocrab: &Octocrab,
    owner: &str,
    repo: &str,
) -> (bool, bool, bool) {
    let mut has_readme = false;
    let mut has_contributing = false;
    let mut has_setup = false;

    // Get repository contents (root directory)
    match octocrab.repos(owner, repo).get_content().send().await {
        Ok(content) => {
            for item in content.items {
                let name = item.name.to_uppercase();

                if name.starts_with("README") {
                    has_readme = true;
                }
                if name.starts_with("CONTRIBUTING") {
                    has_contributing = true;
                }
                if name.starts_with("SETUP")
                    || name.starts_with("INSTALL")
                    || name.starts_with("INSTALLATION")
                {
                    has_setup = true;
                }
            }
        }
        Err(err) => {
            error!("Failed to fetch documentation files in root: {}", err);
        }
    }

    // Also check .github directory if not found
    if !has_contributing || !has_setup {
        match octocrab
            .repos(owner, repo)
            .get_content()
            .path(".github")
            .send()
            .await
        {
            Ok(content) => {
                for item in content.items {
                    let name = item.name.to_uppercase();

                    if !has_contributing && name.starts_with("CONTRIBUTING") {
                        has_contributing = true;
                    }
                    if !has_setup
                        && (name.starts_with("SETUP")
                            || name.starts_with("INSTALL")
                            || name.starts_with("INSTALLATION"))
                    {
                        has_setup = true;
                    }
                }
            }
            Err(err) => {
                error!("Failed to fetch documentation files in .github: {}", err);
            }
        }
    }

    (has_readme, has_contributing, has_setup)
}

async fn get_commits_and_contributors_last_30_days(
    octocrab: &Octocrab,
    owner: &str,
    repo: &str,
) -> Result<(i32, i32), octocrab::Error> {
    let thirty_days_ago = Utc::now() - Duration::days(30);

    let mut contributors = HashSet::new();

    let commits = octocrab
        .repos(owner, repo)
        .list_commits()
        .since(thirty_days_ago)
        .per_page(100)
        .send()
        .await?;

    for commit in &commits.items {
        if let Some(author) = &commit.author {
            contributors.insert(author.login.clone());
        }
    }

    Ok((commits.items.len() as i32, contributors.len() as i32))
}

async fn last_activity_at(octocrab: &Octocrab, owner: &str, repo: &str) -> DateTime<Utc> {
    match octocrab
        .repos(owner, repo)
        .events()
        .per_page(1)
        .send()
        .await
    {
        Ok(events) => {
            if let Some(value) = events.value {
                if let Some(first_event) = value.items.first() {
                    return first_event.created_at;
                }
            }
        }
        Err(err) => {
            error!("Failed to determine last activity: {}", err);
        }
    }
    Utc::now() - Duration::days(100)
}
