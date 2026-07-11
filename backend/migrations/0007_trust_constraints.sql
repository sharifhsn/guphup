CREATE UNIQUE INDEX reports_one_category_per_call_reporter_idx
    ON reports (reporter_user_id, call_id, category)
    WHERE call_id IS NOT NULL;

CREATE TABLE call_access_attempts (
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    window_started_at timestamptz NOT NULL DEFAULT now(),
    failed_attempts integer NOT NULL DEFAULT 0 CHECK (failed_attempts >= 0),
    locked_until timestamptz,
    PRIMARY KEY (call_id, user_id)
);

CREATE INDEX call_access_attempts_locked_idx
    ON call_access_attempts (locked_until)
    WHERE locked_until IS NOT NULL;
