ALTER TABLE calls DROP CONSTRAINT calls_check;

ALTER TABLE calls ADD CONSTRAINT calls_lifecycle_check CHECK (
  (state = 'scheduled' AND started_at IS NULL AND ended_at IS NULL AND cancelled_at IS NULL) OR
  (state = 'live' AND started_at IS NOT NULL AND ended_at IS NULL AND cancelled_at IS NULL) OR
  (state = 'ending' AND started_at IS NOT NULL AND ended_at IS NULL AND cancelled_at IS NULL) OR
  (state = 'ended' AND started_at IS NOT NULL AND ended_at IS NOT NULL AND cancelled_at IS NULL AND ended_at >= started_at) OR
  (state = 'cancelled' AND started_at IS NULL AND ended_at IS NULL AND cancelled_at IS NOT NULL)
);
