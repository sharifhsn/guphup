ALTER TABLE calls
    ADD COLUMN category text NOT NULL DEFAULT 'general'
        CHECK (category ~ '^[a-z0-9_-]{2,64}$'),
    ADD COLUMN allow_raise_hands boolean NOT NULL DEFAULT true;

-- Private access codes are optional and independently rotatable. Only an
-- Argon2id encoded hash is persisted; plaintext exists only in the create or
-- rotation request and must never be logged.
CREATE TABLE call_access_credentials (
    call_id uuid PRIMARY KEY REFERENCES calls(id) ON DELETE CASCADE,
    code_hash text NOT NULL CHECK (char_length(code_hash) BETWEEN 40 AND 512),
    algorithm text NOT NULL CHECK (algorithm = 'argon2id'),
    rotated_at timestamptz NOT NULL DEFAULT now()
);

