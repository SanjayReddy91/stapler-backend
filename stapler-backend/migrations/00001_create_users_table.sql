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

CREATE INDEX IF NOT EXISTS projects_created_at_id_idx
ON projects (created_at DESC, project_id DESC);

CREATE INDEX IF NOT EXISTS ideas_created_at_id_idx
ON ideas (created_at DESC, idea_id DESC);