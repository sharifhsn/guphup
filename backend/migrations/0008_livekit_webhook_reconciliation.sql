CREATE TABLE livekit_webhook_events (
    event_id text PRIMARY KEY CHECK (char_length(event_id) BETWEEN 1 AND 128),
    event_type text NOT NULL CHECK (char_length(event_type) BETWEEN 1 AND 64),
    call_id uuid REFERENCES calls(id) ON DELETE SET NULL,
    room_name text CHECK (room_name IS NULL OR char_length(room_name) BETWEEN 1 AND 128),
    participant_identity text CHECK (
        participant_identity IS NULL OR char_length(participant_identity) BETWEEN 1 AND 256
    ),
    participant_user_id uuid REFERENCES users(id) ON DELETE SET NULL,
    disconnect_reason integer,
    provider_created_at timestamptz NOT NULL,
    received_at timestamptz NOT NULL DEFAULT now(),
    processed_at timestamptz,
    metadata jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(metadata) = 'object')
);

CREATE INDEX livekit_webhook_events_call_idx
    ON livekit_webhook_events (call_id, provider_created_at DESC)
    WHERE call_id IS NOT NULL;

CREATE INDEX livekit_webhook_events_participant_idx
    ON livekit_webhook_events (participant_user_id, provider_created_at DESC)
    WHERE participant_user_id IS NOT NULL;
