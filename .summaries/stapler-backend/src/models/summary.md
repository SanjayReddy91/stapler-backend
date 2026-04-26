

# models

## Purpose

Defines data models for a REST API backend supporting a project management system. Provides request/response structures, database entities, and validation for users, projects, and ideas. Users can create accounts, post projects with GitHub repository links, and submit ideas linked to projects.

## Key Components

- **common.rs**: `ApiResponse<T>` wrapper with success status, data, and message fields for consistent API responses.
- **user.rs**: CreateRequest with validation, database entity with sqlx mapping, and multiple response types.
- **project.rs**: CreateRequest, database entity, ProjectStatsFromGithub struct tracking GitHub metrics (commits, issues, contributors, scoring), and response types.
- **idea.rs**: CreateRequest with state transitions (Open, InProgress), database entity, cursor-based pagination, and response types.
- **mod.rs**: Exports all models for use by service and handler layers.

## Internal Dependencies

Used by the service and handler layers for business logic and HTTP routing. The models themselves depend on external crates: serde (JSON serialization), sqlx (PostgreSQL operations), chrono (timestamps), and validator_derive (input validation).

## Notes

The project model includes derived scoring metrics (freshness, activity, balance, need, clarity) calculated from GitHub data.