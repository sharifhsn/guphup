CREATE TYPE report_status AS ENUM ('open', 'reviewing', 'resolved', 'dismissed');
CREATE TYPE moderation_action_kind AS ENUM ('warning', 'remove_from_call', 'suspend', 'ban');
CREATE TYPE audit_actor_type AS ENUM ('user', 'system', 'admin');

CREATE TABLE reports (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    reporter_user_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    reported_user_id uuid REFERENCES users(id) ON DELETE RESTRICT,
    call_id uuid REFERENCES calls(id) ON DELETE SET NULL,
    category text NOT NULL CHECK (char_length(category) BETWEEN 1 AND 64),
    details text CHECK (char_length(details) <= 4000),
    status report_status NOT NULL DEFAULT 'open',
    created_at timestamptz NOT NULL DEFAULT now(),
    resolved_at timestamptz,
    CHECK (reported_user_id IS NOT NULL OR call_id IS NOT NULL),
    CHECK (reported_user_id IS NULL OR reported_user_id <> reporter_user_id),
    CHECK ((status IN ('resolved', 'dismissed')) = (resolved_at IS NOT NULL))
);
CREATE INDEX reports_queue_idx ON reports (created_at) WHERE status IN ('open', 'reviewing');

CREATE TABLE moderation_actions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id uuid REFERENCES reports(id) ON DELETE SET NULL,
    subject_user_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    actor_user_id uuid REFERENCES users(id) ON DELETE RESTRICT,
    action moderation_action_kind NOT NULL,
    reason text NOT NULL CHECK (char_length(reason) BETWEEN 1 AND 1000),
    expires_at timestamptz,
    reversed_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (actor_user_id IS NULL OR actor_user_id <> subject_user_id),
    CHECK (expires_at IS NULL OR expires_at > created_at),
    CHECK (reversed_at IS NULL OR reversed_at >= created_at)
);
CREATE INDEX moderation_subject_active_idx ON moderation_actions (subject_user_id, action, created_at DESC)
    WHERE reversed_at IS NULL;

CREATE TABLE user_blocks (
    blocker_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    blocked_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (blocker_user_id, blocked_user_id),
    CHECK (blocker_user_id <> blocked_user_id)
);
CREATE INDEX user_blocks_blocked_idx ON user_blocks (blocked_user_id);

CREATE TABLE audience_sessions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    idempotency_key uuid NOT NULL,
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at timestamptz NOT NULL DEFAULT now(),
    left_at timestamptz,
    reconnect_count integer NOT NULL DEFAULT 0 CHECK (reconnect_count >= 0),
    last_reconnected_at timestamptz,
    verified_at timestamptz,
    verification_method text CHECK (verification_method IS NULL OR char_length(verification_method) BETWEEN 1 AND 64),
    fraud_score numeric(5,4) CHECK (fraud_score BETWEEN 0 AND 1),
    fraud_flags jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(fraud_flags) = 'array'),
    client_metadata jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(client_metadata) = 'object'),
    UNIQUE (user_id, idempotency_key),
    CHECK (left_at IS NULL OR left_at >= joined_at),
    CHECK ((last_reconnected_at IS NULL) = (reconnect_count = 0)),
    CHECK ((verified_at IS NULL) = (verification_method IS NULL))
);
CREATE INDEX audience_sessions_call_joined_idx ON audience_sessions (call_id, joined_at);
CREATE UNIQUE INDEX audience_sessions_one_active_idx ON audience_sessions (call_id, user_id) WHERE left_at IS NULL;
CREATE INDEX audience_sessions_verification_idx ON audience_sessions (call_id, verified_at) WHERE verified_at IS NOT NULL;

CREATE TABLE host_ranking_snapshots (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    host_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    ranking_version text NOT NULL CHECK (char_length(ranking_version) BETWEEN 1 AND 64),
    score numeric(12,6) NOT NULL,
    rank_position integer CHECK (rank_position > 0),
    inputs jsonb NOT NULL CHECK (jsonb_typeof(inputs) = 'object'),
    explanation jsonb NOT NULL CHECK (jsonb_typeof(explanation) = 'object'),
    calculated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (host_user_id, ranking_version, calculated_at)
);
CREATE INDEX host_ranking_latest_idx ON host_ranking_snapshots (ranking_version, calculated_at DESC, score DESC);

CREATE TABLE audit_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    occurred_at timestamptz NOT NULL DEFAULT now(),
    actor_type audit_actor_type NOT NULL,
    actor_user_id uuid REFERENCES users(id) ON DELETE SET NULL,
    action text NOT NULL CHECK (char_length(action) BETWEEN 1 AND 128),
    subject_type text NOT NULL CHECK (char_length(subject_type) BETWEEN 1 AND 64),
    subject_id uuid,
    request_id uuid,
    metadata jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(metadata) = 'object'),
    CHECK ((actor_type = 'user' AND actor_user_id IS NOT NULL) OR actor_type <> 'user')
);
CREATE INDEX audit_events_subject_idx ON audit_events (subject_type, subject_id, occurred_at DESC);
CREATE INDEX audit_events_actor_idx ON audit_events (actor_user_id, occurred_at DESC) WHERE actor_user_id IS NOT NULL;
