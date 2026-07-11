ALTER TABLE audience_sessions
    ADD COLUMN livekit_participant_sid text
        CHECK (livekit_participant_sid IS NULL OR char_length(livekit_participant_sid) BETWEEN 1 AND 256);

CREATE UNIQUE INDEX audience_sessions_livekit_sid_idx
    ON audience_sessions (call_id, livekit_participant_sid)
    WHERE livekit_participant_sid IS NOT NULL;

ALTER TABLE livekit_webhook_events
    ADD COLUMN participant_sid text
        CHECK (participant_sid IS NULL OR char_length(participant_sid) BETWEEN 1 AND 256);

CREATE INDEX livekit_webhook_participant_sid_idx
    ON livekit_webhook_events (call_id, participant_sid, provider_created_at)
    WHERE participant_sid IS NOT NULL;

CREATE TABLE user_block_ejections (
    blocker_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    blocked_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    participant_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    room_name text NOT NULL CHECK (char_length(room_name) BETWEEN 1 AND 128),
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    last_attempted_at timestamptz,
    completed_at timestamptz,
    last_error text CHECK (last_error IS NULL OR char_length(last_error) BETWEEN 1 AND 128),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker_user_id, blocked_user_id, call_id, participant_user_id),
    CHECK (blocker_user_id <> blocked_user_id),
    CHECK (participant_user_id IN (blocker_user_id, blocked_user_id)),
    CHECK (completed_at IS NULL OR last_error IS NULL)
);

CREATE INDEX user_block_ejections_pending_idx
    ON user_block_ejections (blocker_user_id, blocked_user_id, created_at)
    WHERE completed_at IS NULL;
