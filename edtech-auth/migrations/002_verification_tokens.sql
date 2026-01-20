-- Migration 002: Verification Tokens
-- Magic Links, OTP, Email Verification

CREATE TABLE verification_tokens (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    token_hash VARCHAR(64) NOT NULL,  -- SHA256 of token (never store plaintext)
    token_type VARCHAR(20) NOT NULL,  -- 'magic_link', 'otp', 'email_verify', 'password_reset'
    client_id UUID REFERENCES clients(id),  -- Device binding for security
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,  -- Set when token is consumed (prevents replay)
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_verification_tokens_hash ON verification_tokens(token_hash);
CREATE INDEX idx_verification_tokens_user ON verification_tokens(user_id);
CREATE INDEX idx_verification_tokens_expires ON verification_tokens(expires_at) WHERE used_at IS NULL;

-- WebAuthn Credentials (Passkeys)
CREATE TABLE passkeys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    credential_id BYTEA UNIQUE NOT NULL,
    public_key BYTEA NOT NULL,
    counter INT DEFAULT 0,
    name VARCHAR(100),  -- User-friendly name like "MacBook Pro"
    transports TEXT[],  -- ['usb', 'nfc', 'ble', 'internal']
    created_at TIMESTAMPTZ DEFAULT NOW(),
    last_used_at TIMESTAMPTZ
);

CREATE INDEX idx_passkeys_user ON passkeys(user_id);
CREATE INDEX idx_passkeys_credential ON passkeys(credential_id);
