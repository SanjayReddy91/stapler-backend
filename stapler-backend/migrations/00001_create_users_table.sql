CREATE TABLE IF NOT EXISTS users (
    user_id VARCHAR(255) PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    is_mentor BOOLEAN DEFAULT FALSE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    project_id VARCHAR(255) PRIMARY KEY,
    project_name VARCHAR(255) NOT NULL,
    repo_link VARCHAR(255) NOT NULL,
    description TEXT,
    tags TEXT[] NOT NULL,
    difficulty TEXT NOT NULL,
    user_id VARCHAR(255) NOT NULL REFERENCES users(user_id),
    like_count INTEGER DEFAULT 0 NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS ideas (
    idea_id VARCHAR(255) PRIMARY KEY,
    summary TEXT NOT NULL,
    description TEXT NOT NULL,
    tags TEXT[] NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('open', 'in_progress')),
    linked_project_id VARCHAR(255) REFERENCES projects(project_id) ON DELETE SET NULL,
    user_id VARCHAR(255) NOT NULL REFERENCES users(user_id),
    like_count INTEGER DEFAULT 0 NOT NULL,
    difficulty TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL
);

CREATE TABLE IF NOT EXISTS project_likes (
    like_id SERIAL PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL REFERENCES users(user_id),
    project_id VARCHAR(255) NOT NULL REFERENCES projects(project_id),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE (user_id, project_id)
);

CREATE TABLE IF NOT EXISTS idea_likes (
    like_id SERIAL PRIMARY KEY,
    user_id VARCHAR(255) NOT NULL REFERENCES users(user_id),
    idea_id VARCHAR(255) NOT NULL REFERENCES ideas(idea_id),
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    UNIQUE (user_id, idea_id)
);

CREATE TABLE IF NOT EXISTS project_stats (
    project_id VARCHAR(255) PRIMARY KEY REFERENCES projects(project_id),
    commit_count_30d INTEGER DEFAULT 0 NOT NULL, -- Max only 100 for now due to pagination limit
    open_issue_count INTEGER DEFAULT 0 NOT NULL, -- Max only 100 for now due to pagination limit
    good_first_issues_count INTEGER DEFAULT 0 NOT NULL, -- Max only 100 for now due to pagination limit
    bug_enhancement_issues_count INTEGER DEFAULT 0 NOT NULL, -- Max only 100 for now due to pagination limit
    unassigned_issues_count INTEGER DEFAULT 0 NOT NULL, -- Max only 100 for now due to pagination limit
    active_contributors_count_30d INTEGER DEFAULT 0 NOT NULL,
    has_readme BOOLEAN DEFAULT FALSE NOT NULL,
    has_contributing_md BOOLEAN DEFAULT FALSE NOT NULL,
    has_setup_instructions BOOLEAN DEFAULT FALSE NOT NULL,
    days_since_created INTEGER DEFAULT 0 NOT NULL, -- Default value should be 1971 to not game system if not inserted
    days_since_last_activity INTEGER DEFAULT 0 NOT NULL, -- Default value should be 1971 to not game system if no activity yet
    mentors_backed_count INTEGER DEFAULT 0 NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP NOT NULL,
    -- Derived metrics calculated during data ingestion and updated here
    freshness_score FLOAT DEFAULT 0.0 NOT NULL, -- exp( -days_since_created / 14)
    activity_score FLOAT DEFAULT 0.0 NOT NULL, -- 0.6*exp(-days_since_last_activity / 7) + 0.4*tanh(commit_count_30d/(5*active_contributors_count_30d)
    balance_score FLOAT DEFAULT 0.0 NOT NULL, -- 1 / (active_contributors_count_30d + 1)
    need_score FLOAT DEFAULT 0.0 NOT NULL, -- unassigned_issues_count * activity_score
    clarity_score FLOAT DEFAULT 0.0 NOT NULL -- has_readme (0.4) + has_contributing_md (0.3) + has_setup_instructions (0.3)
)

-- Views for all the buckets

-- Needs contribution now bucket
CREATE VIEW needs_contribution_now AS
SELECT 
    p.project_id,
    p.project_name,
    p.tags,
    p.like_count,
    p.difficulty,
    p.created_at,
    (
        0.45 * ps.need_score +
        0.25 * ps.balance_score +
        0.20 * ps.activity_score +
        0.10 * ps.clarity_score 
    ) AS score
FROM projects p
JOIN project_stats ps ON p.project_id = ps.project_id
WHERE
    ps.unassigned_issues_count >= 3 AND
    ps.activity_score >= 0.3 AND
    ps.active_contributors_count_30d <= 5;

-- Mentor Backed bucket
CREATE VIEW mentor_backed AS
SELECT 
    p.project_id,
    p.project_name,
    p.tags,
    p.like_count,
    p.difficulty,
    p.created_at,
    (
        0.40 * ps.activity_score +
        0.25 * ps.mentors_backed_count +
        0.20 * ps.clarity_score +
        0.15 * ps.freshness_score
    ) AS score
FROM projects p
JOIN project_stats ps ON p.project_id = ps.project_id
WHERE 
    ps.mentors_backed_count >= 1;

-- Beginner Friendly bucket
CREATE VIEW beginner_friendly AS
SELECT 
    p.project_id,
    p.project_name,
    p.tags,
    p.like_count,
    p.difficulty,
    p.created_at,
    (
        0.35 * ps.clarity_score +
        0.30 * ps.good_first_issues_count +
        0.20 * ps.balance_score +
        0.15 * ps.freshness_score
    ) AS score
FROM projects p
JOIN project_stats ps ON p.project_id = ps.project_id
WHERE
    p.difficulty = 'Beginner' AND
    ps.clarity_score >= 0.6 AND
    ps.good_first_issues_count >= 1;

-- Advanced bucket
CREATE VIEW advanced AS
SELECT
    p.project_id,
    p.project_name,
    p.tags,
    p.like_count,
    p.difficulty,
    p.created_at,
    (
        0.40 * ps.activity_score +
        0.30 * ps.bug_enhancement_issues_count +
        0.20 * ps.need_score +
        0.10 * ps.balance_score
    ) AS score
FROM projects p
JOIN project_stats ps ON p.project_id = ps.project_id
WHERE
    p.difficulty != 'Beginner' AND
    ps.activity_score >= 0.4 AND
    ps.bug_enhancement_issues_count >= 2;

-- Newly Added bucket
CREATE VIEW newly_added AS
SELECT
    p.project_id,
    p.project_name,
    p.tags,
    p.like_count,
    p.difficulty,
    p.created_at,
    ps.freshness_score * ((RANDOM() * 0.4) + 0.8) AS score -- Adding slight randomness to freshness score
FROM projects p
JOIN project_stats ps ON p.project_id = ps.project_id
WHERE
    ps.days_since_created <= 3;

CREATE INDEX IF NOT EXISTS projects_created_at_id_idx
ON projects (created_at DESC, project_id DESC);

CREATE INDEX IF NOT EXISTS ideas_created_at_id_idx
ON ideas (created_at DESC, idea_id DESC);