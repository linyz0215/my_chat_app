-- Add migration script here
CREATE TABLE IF NOT EXISTS Users (
    id BIGSERIAL PRIMARY KEY,
    username TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TYPE chat_type AS ENUM (
    'single',
    'group',
    'private_channel',
    'public_channel'
);

CREATE TABLE IF NOT EXISTS Chat (
    id BIGSERIAL PRIMARY KEY,
    chatname TEXT NOT NULL,
    type chat_type NOT NULL,
    members BIGINT[] NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS Messages (
    id BIGSERIAL PRIMARY KEY,
    chat_id BIGINT NOT NULL REFERENCES Chat(id) ON DELETE CASCADE,
    sender_id BIGINT NOT NULL REFERENCES Users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    files TEXT[] DEFAULT '{}',
    timestamp TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS UserPresence (
    user_id BIGINT PRIMARY KEY REFERENCES Users(id) ON DELETE CASCADE,
    last_seen_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS ChatReadState (
    user_id BIGINT NOT NULL REFERENCES Users(id) ON DELETE CASCADE,
    chat_id BIGINT NOT NULL REFERENCES Chat(id) ON DELETE CASCADE,
    last_read_message_id BIGINT,
    PRIMARY KEY (user_id, chat_id)
);