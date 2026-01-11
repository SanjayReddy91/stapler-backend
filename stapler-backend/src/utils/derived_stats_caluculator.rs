use crate::models::project::{ProjectStats, ProjectStatsFromGithub};

pub fn calculate_derived_stats(projects: Vec<ProjectStatsFromGithub>) -> Vec<ProjectStats> {
    let mut project_stats = vec![];
    for project in projects {
        let freshness_score = (-project.days_since_created as f32 / 14.0).exp();
        let activity_score = 0.6 * (-project.days_since_last_activity as f32 / 7.0).exp()
            + 0.4
                * (project.commit_count_30d as f32
                    / (5.0 * (project.active_contributors_count_30d as f32) + 1.0))
                    .tanh();
        let balance_score = 1.0 / (project.active_contributors_count_30d as f32 + 1.0);
        let need_score = project.unassigned_issues_count as f32 * activity_score;
        let mut clarity_score = 0.0;

        if project.has_readme {
            clarity_score += 0.4;
        }
        if project.has_contributing_md {
            clarity_score += 0.3;
        }
        if project.has_setup_instructions {
            clarity_score += 0.3;
        }

        project_stats.push(ProjectStats {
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
            freshness_score: freshness_score,
            activity_score: activity_score,
            balance_score: balance_score,
            need_score: need_score,
            clarity_score: clarity_score,
        });
    }

    project_stats
}
