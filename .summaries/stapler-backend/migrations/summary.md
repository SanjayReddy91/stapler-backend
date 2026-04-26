

# migrations

## Purpose

Defines the database schema and materialized views for a mentorship matching platform. Creates five core tables for users, projects, ideas, likes, and project statistics, along with five SQL views that serve as pre-computed "buckets" for categorized project discovery.

## Key Components

**Tables:**
- `users` — User accounts with mentor identification
- `projects` — Mentor-submitted projects with repo links and difficulty levels
- `ideas` — Proposal entries that can reference projects
- `idea_likes` — User-idea relationships with unique constraint
- `project_stats` — Metrics table capturing GitHub data (commits, issues, contributors, docs) and computing five scoring dimensions (freshness, activity, balance, need, clarity)

**Views (discovery buckets):**
- `needs_contribution_now` — Projects with unassigned issues
- `mentor_backed` — Mentor-approved projects
- `beginner_friendly` — Accessible projects with good first issues
- `advanced` — High-difficulty active projects
- `newly_added` — Recent additions with randomized scoring

**Indexes:** Two indexes optimize temporal sorting on projects and ideas.

## Internal Dependencies

This module defines the foundational data model. All other application modules (API handlers, business logic, frontend) depend on these table and view definitions for data persistence and retrieval.

## Notes

The scoring logic (five dimensions) is pre-computed at ingestion time and stored in `project_stats`, allowing the application to expose categorized rankings through database views rather than computing them at runtime.