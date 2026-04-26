

# utils

## Purpose

Provides utility functions for the stapler-backend HTTP server, specifically for ID generation, GitHub project statistics fetching, and URL validation. These utilities support a project discovery or ranking system that evaluates open-source projects for recommendation or filtering purposes.

## Key Components

- **id_generator**: Generates unique identifiers for User, Project, and Idea entities using SHA256 hashing of a seed string combined with the current timestamp. IDs are prefixed with "u_", "p_", or "i_" and truncated to 16 hex characters.

- **project_stats_fetcher**: Async module that fetches and computes metrics for GitHub repositories. Uses the octocrab library with a semaphore for controlled concurrency. Computes five scoring metrics: freshness_score, activity_score, balance_score, need_score, and clarity_score. Makes 9 API calls per project.

- **url_checker**: Validates Git URLs by invoking `git ls-remote` as a subprocess and parses GitHub URLs to extract owner and repository names.

## Internal Dependencies

- Uses the [octocrab](https://github.com/XAMPPRocky/octocrab) crate for GitHub API interactions

## Notes

The error handling in project_stats_fetcher distinguishes between hard failures (4xx errors, rate limiting) that halt execution and soft failures that return default values.