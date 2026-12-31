CREATE TABLE IF NOT EXISTS user_profile (
    user_uuid UUID PRIMARY KEY,

    username VARCHAR(32) NOT NULL UNIQUE,
    first_name VARCHAR(32) DEFAULT 'Nodebook',
    last_name VARCHAR(32) DEFAULT 'User',
    bio VARCHAR(500) DEFAULT '',
    
    showcase UUID[] DEFAULT '{}'
);

CREATE INDEX idx_user_profile_username ON user_profile(username);