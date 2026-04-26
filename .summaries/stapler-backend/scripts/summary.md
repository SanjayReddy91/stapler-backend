

# scripts

## Purpose

Contains operational shell scripts for the stapler-backend project. These scripts handle maintenance and administrative tasks that run externally to the application, such as triggering statistics updates.

## Key Components

- **update_stats.sh** — Shell script that makes an HTTP POST request to `http://localhost:3000/projects/internal_actions/updateStats`. Logs successful and failed API calls with timestamps, HTTP status codes, and response bodies to a local log file. Intended for scheduled or manual execution.

## Internal Dependencies

- Requires the Rust backend server running on port 3000
- Depends on the `/projects/internal_actions/updateStats` API endpoint being available

## Notes

The script appears to trigger computation of project statistics (e.g., task counts, completion rates) via an internal API, suggesting the backend handles aggregate metric calculations.