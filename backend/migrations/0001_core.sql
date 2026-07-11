CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TYPE call_state AS ENUM ('scheduled', 'live', 'ended', 'cancelled');
CREATE TYPE call_access AS ENUM ('public', 'private', 'invite_only');
CREATE TYPE call_member_role AS ENUM ('host', 'cohost', 'speaker', 'listener');

CREATE TABLE users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    handle text NOT NULL CHECK (handle ~ '^[a-z0-9_]{3,32}$'),
    display_name text NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 80),
    bio text CHECK (char_length(bio) <= 500),
    avatar_url text,
    disabled_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (handle)
);

CREATE TABLE provider_identities (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider text NOT NULL CHECK (provider ~ '^[a-z0-9_-]{2,32}$'),
    provider_subject text NOT NULL CHECK (char_length(provider_subject) BETWEEN 1 AND 255),
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (provider, provider_subject),
    UNIQUE (user_id, provider)
);

CREATE TABLE calls (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    host_user_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 160),
    description text CHECK (char_length(description) <= 2000),
    state call_state NOT NULL DEFAULT 'scheduled',
    access call_access NOT NULL DEFAULT 'public',
    scheduled_for timestamptz,
    started_at timestamptz,
    ended_at timestamptz,
    cancelled_at timestamptz,
    livekit_room_name text UNIQUE CHECK (livekit_room_name IS NULL OR char_length(livekit_room_name) BETWEEN 1 AND 128),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (
      (state = 'scheduled' AND started_at IS NULL AND ended_at IS NULL AND cancelled_at IS NULL) OR
      (state = 'live' AND started_at IS NOT NULL AND ended_at IS NULL AND cancelled_at IS NULL) OR
      (state = 'ended' AND started_at IS NOT NULL AND ended_at IS NOT NULL AND cancelled_at IS NULL AND ended_at >= started_at) OR
      (state = 'cancelled' AND started_at IS NULL AND ended_at IS NULL AND cancelled_at IS NOT NULL)
    )
);

CREATE INDEX calls_public_discovery_idx ON calls (state, scheduled_for DESC NULLS LAST, created_at DESC)
    WHERE access = 'public' AND state IN ('scheduled', 'live');
CREATE INDEX calls_host_idx ON calls (host_user_id, created_at DESC);

CREATE TABLE call_memberships (
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role call_member_role NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (call_id, user_id)
);
CREATE INDEX call_memberships_user_idx ON call_memberships (user_id, created_at DESC);
CREATE UNIQUE INDEX call_single_host_idx ON call_memberships (call_id) WHERE role = 'host';

-- Store only a cryptographic hash. Raw invite secrets must never enter the database.
CREATE TABLE call_invites (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    created_by_user_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    token_hash bytea NOT NULL CHECK (octet_length(token_hash) >= 32),
    intended_role call_member_role NOT NULL DEFAULT 'listener' CHECK (intended_role <> 'host'),
    expires_at timestamptz NOT NULL,
    max_uses integer NOT NULL DEFAULT 1 CHECK (max_uses > 0),
    use_count integer NOT NULL DEFAULT 0 CHECK (use_count >= 0 AND use_count <= max_uses),
    revoked_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (token_hash),
    CHECK (expires_at > created_at),
    CHECK (revoked_at IS NULL OR revoked_at >= created_at)
);
CREATE INDEX call_invites_active_idx ON call_invites (call_id, expires_at) WHERE revoked_at IS NULL;

CREATE TABLE follows (
    follower_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    followed_user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (follower_user_id, followed_user_id),
    CHECK (follower_user_id <> followed_user_id)
);
CREATE INDEX follows_followed_idx ON follows (followed_user_id, created_at DESC);

CREATE TABLE call_ratings (
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    rating smallint NOT NULL CHECK (rating BETWEEN 1 AND 5),
    would_return boolean NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (call_id, user_id)
);

CREATE FUNCTION set_updated_at() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.updated_at = now();
  RETURN NEW;
END
$$;

CREATE TRIGGER users_set_updated_at BEFORE UPDATE ON users
FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER calls_set_updated_at BEFORE UPDATE ON calls
FOR EACH ROW EXECUTE FUNCTION set_updated_at();
