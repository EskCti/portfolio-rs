CREATE TABLE identity_access.admin_user (
    id uuid PRIMARY KEY,
    email varchar(254) NOT NULL UNIQUE,
    password_hash text NOT NULL,
    reset_token_hash text,
    reset_expires_at timestamptz,
    status varchar(20) NOT NULL DEFAULT 'active'
        CHECK (status IN ('active', 'inactive')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- INV-IA-3: no máximo um administrador ativo.
CREATE UNIQUE INDEX admin_user_single_active
    ON identity_access.admin_user (status)
    WHERE status = 'active';

CREATE TABLE identity_access.session (
    id uuid PRIMARY KEY,
    admin_user_id uuid NOT NULL
        REFERENCES identity_access.admin_user (id) ON DELETE CASCADE,
    token_hash text NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX session_admin_user_idx
    ON identity_access.session (admin_user_id);

CREATE TABLE identity_access.password_reset_token (
    id uuid PRIMARY KEY,
    admin_user_id uuid NOT NULL
        REFERENCES identity_access.admin_user (id) ON DELETE CASCADE,
    token_hash text NOT NULL UNIQUE,
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX password_reset_token_admin_user_idx
    ON identity_access.password_reset_token (admin_user_id);
