CREATE TYPE ad_campaign_state AS ENUM ('draft', 'active', 'paused', 'completed', 'cancelled');
CREATE TYPE ad_reservation_state AS ENUM ('held', 'confirmed', 'released', 'expired');
CREATE TYPE ad_settlement_state AS ENUM ('pending', 'approved', 'rejected', 'exported');

-- These tables describe the advertising boundary only. They deliberately contain
-- no payment method, processor customer, charge, or payout identifiers.
CREATE TABLE ad_campaigns (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    advertiser_user_id uuid NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 160),
    state ad_campaign_state NOT NULL DEFAULT 'draft',
    starts_at timestamptz NOT NULL,
    ends_at timestamptz NOT NULL,
    creative_uri text NOT NULL CHECK (char_length(creative_uri) BETWEEN 1 AND 2048),
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (ends_at > starts_at)
);
CREATE INDEX ad_campaigns_active_idx ON ad_campaigns (starts_at, ends_at) WHERE state = 'active';

CREATE TABLE ad_targeting_rules (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    campaign_id uuid NOT NULL REFERENCES ad_campaigns(id) ON DELETE CASCADE,
    rule jsonb NOT NULL CHECK (jsonb_typeof(rule) = 'object'),
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ad_targeting_campaign_idx ON ad_targeting_rules (campaign_id);

CREATE TABLE ad_inventory (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    call_id uuid NOT NULL REFERENCES calls(id) ON DELETE CASCADE,
    slot_key text NOT NULL CHECK (slot_key ~ '^[a-z0-9_-]{1,64}$'),
    available_at timestamptz NOT NULL,
    duration_seconds integer NOT NULL CHECK (duration_seconds BETWEEN 1 AND 3600),
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (call_id, slot_key)
);
CREATE INDEX ad_inventory_available_idx ON ad_inventory (available_at);

CREATE TABLE ad_reservations (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    inventory_id uuid NOT NULL REFERENCES ad_inventory(id) ON DELETE RESTRICT,
    campaign_id uuid NOT NULL REFERENCES ad_campaigns(id) ON DELETE RESTRICT,
    state ad_reservation_state NOT NULL DEFAULT 'held',
    held_until timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (held_until > created_at)
);
CREATE UNIQUE INDEX ad_reservations_one_active_idx ON ad_reservations (inventory_id)
    WHERE state IN ('held', 'confirmed');
CREATE INDEX ad_reservations_campaign_idx ON ad_reservations (campaign_id, created_at DESC);

CREATE TABLE ad_verified_plays (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    reservation_id uuid NOT NULL REFERENCES ad_reservations(id) ON DELETE RESTRICT,
    audience_session_id uuid NOT NULL REFERENCES audience_sessions(id) ON DELETE RESTRICT,
    played_at timestamptz NOT NULL,
    duration_seconds integer NOT NULL CHECK (duration_seconds > 0),
    verification_evidence jsonb NOT NULL CHECK (jsonb_typeof(verification_evidence) = 'object'),
    verified_at timestamptz NOT NULL,
    UNIQUE (reservation_id, audience_session_id),
    CHECK (verified_at >= played_at)
);
CREATE INDEX ad_verified_plays_reservation_idx ON ad_verified_plays (reservation_id, verified_at);

CREATE TABLE ad_settlement_records (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    campaign_id uuid NOT NULL REFERENCES ad_campaigns(id) ON DELETE RESTRICT,
    period_start timestamptz NOT NULL,
    period_end timestamptz NOT NULL,
    verified_play_count bigint NOT NULL CHECK (verified_play_count >= 0),
    amount_minor bigint NOT NULL CHECK (amount_minor >= 0),
    currency char(3) NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    state ad_settlement_state NOT NULL DEFAULT 'pending',
    calculation_inputs jsonb NOT NULL CHECK (jsonb_typeof(calculation_inputs) = 'object'),
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (campaign_id, period_start, period_end),
    CHECK (period_end > period_start)
);
