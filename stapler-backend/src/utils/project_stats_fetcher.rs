use crate::models::project::ProjectStatsFromGithub;
use chrono::{DateTime, Duration, Utc};
use octocrab::{Octocrab, params::State};
use std::collections::HashSet;

///
/// TODO: Should this use paralell processing? *****
pub async fn fetch_project_stats(
    owner: &str,
    repo_name: &str,
    project_id: &str,
    created_at: DateTime<Utc>,
) -> octocrab::Result<ProjectStatsFromGithub> {
    //TODO: Need to fetch github token somehow
    let token = "some_token".to_string();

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
/// TODO: Handle errors better: 4xx -> not authenticated or rate limit exceed. (Dont retry and stop operation from there.) *****
/// TODO: Use Arc<Mutex<Vec<T>>> when making calls paralelly if needed. If only single thread of execution then just use vector. *****
async fn fetch_project_stats_internal(
    octocrab: Octocrab,
    owner: &str,
    repo_name: &str,
    project_id: &str,
    created_at: DateTime<Utc>,
) -> Result<ProjectStatsFromGithub, octocrab::Error> {
    let open_issues_count = count_issues(&octocrab, owner, repo_name, State::Open, None).await?; // 1 api call

    let good_first_issues_count = count_issues(
        &octocrab,
        owner,
        repo_name,
        State::Open,
        Some("good first issue"),
    )
    .await?; // 1 api call

    let bug_issues_count =
        count_issues(&octocrab, owner, repo_name, State::Open, Some("bug")).await?; // 1 api call

    let enhancement_issues_count = count_issues(
        &octocrab,
        owner,
        repo_name,
        State::Open,
        Some("enhancement"),
    )
    .await?; // 1 api call

    let unassigned_count = count_unassigned_issues(&octocrab, owner, repo_name).await?; // 1 call

    let commit_info =
        get_commits_and_contributors_last_30_days(&octocrab, owner, repo_name).await?; // 1 call

    let beginner_info = check_documentation_files(&octocrab, owner, repo_name).await; // 2 API calls

    let last_activity_at = last_activity_at(&octocrab, owner, repo_name).await; // 1 call
    let last_activity_diff = Utc::now() - last_activity_at;
    let created_diff = Utc::now() - created_at;

    let freshness_score = (-created_diff.num_days() as f32 / 14.0).exp();
    let activity_score = 0.6 * (-last_activity_diff.num_days() as f32 / 7.0).exp()
        + 0.4 * (commit_info.0 as f32 / (5.0 * (commit_info.1 as f32) + 1.0)).tanh();
    let balance_score = 1.0 / (commit_info.1 as f32 + 1.0);
    let need_score = unassigned_count as f32 * activity_score;
    let mut clarity_score = 0.0;

    //readme
    if beginner_info.0 {
        clarity_score += 0.4;
    }
    //contriubuting md
    if beginner_info.1 {
        clarity_score += 0.3;
    }
    //instructions setup
    if beginner_info.2 {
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
        has_readme: beginner_info.0,
        has_contributing_md: beginner_info.1,
        has_setup_instructions: beginner_info.2,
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
        Err(_) => {}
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
            Err(_) => {}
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
        Err(_) => {}
    }
    Utc::now() - Duration::days(100)
}
