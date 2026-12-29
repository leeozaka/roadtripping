CREATE TABLE IF NOT EXISTS workspaces (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    data jsonb NOT NULL
);

CREATE TABLE IF NOT EXISTS workspace_members (
    workspace_id bigint NOT NULL REFERENCES workspaces ON DELETE CASCADE,
    subject text NOT NULL,
    person_id integer NOT NULL CHECK (person_id >= 0),
    preferences jsonb NOT NULL DEFAULT '{}',
    PRIMARY KEY (workspace_id, subject),
    UNIQUE (workspace_id, person_id)
);

CREATE INDEX IF NOT EXISTS workspace_members_subject ON workspace_members (subject);

CREATE TABLE IF NOT EXISTS workspace_invitations (
    workspace_id bigint NOT NULL REFERENCES workspaces ON DELETE CASCADE,
    email text NOT NULL,
    expires_at timestamptz NOT NULL DEFAULT now() + interval '7 days',
    PRIMARY KEY (workspace_id, email)
);

CREATE INDEX IF NOT EXISTS workspace_invitations_email ON workspace_invitations (email);

CREATE TABLE IF NOT EXISTS workspace_accounts (
    subject text PRIMARY KEY,
    notice_version integer,
    consented_at timestamptz,
    deleted_at timestamptz
);

ALTER TABLE workspaces ADD COLUMN IF NOT EXISTS revision bigint NOT NULL DEFAULT 0;
