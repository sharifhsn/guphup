ALTER TABLE audience_sessions
    ADD COLUMN livekit_room_sid text
        CHECK (livekit_room_sid IS NULL OR char_length(livekit_room_sid) BETWEEN 1 AND 256);

CREATE INDEX audience_sessions_livekit_room_sid_idx
    ON audience_sessions (call_id, livekit_room_sid)
    WHERE livekit_room_sid IS NOT NULL;

ALTER TABLE livekit_webhook_events
    ADD COLUMN room_sid text
        CHECK (room_sid IS NULL OR char_length(room_sid) BETWEEN 1 AND 256);

CREATE INDEX livekit_webhook_room_sid_idx
    ON livekit_webhook_events (call_id, room_sid, provider_created_at)
    WHERE room_sid IS NOT NULL;
