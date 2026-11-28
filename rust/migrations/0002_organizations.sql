-- 组织 / 岗位 / 组织成员（单组织模型：一个用户属于一个组织）

CREATE TABLE organizations (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    owner_id   TEXT NOT NULL REFERENCES users(id),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE org_positions (
    id              TEXT PRIMARY KEY,
    organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    "order"         INTEGER NOT NULL DEFAULT 0,
    UNIQUE (organization_id, name)
);

CREATE TABLE org_members (
    id              TEXT PRIMARY KEY,
    organization_id TEXT NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    user_id         TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    position_id     TEXT NOT NULL REFERENCES org_positions(id),
    created_at      TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (organization_id, user_id)
);

ALTER TABLE projects ADD COLUMN organization_id TEXT REFERENCES organizations(id) ON DELETE SET NULL;

CREATE INDEX idx_org_members_user ON org_members(user_id);
CREATE INDEX idx_org_members_org ON org_members(organization_id);
CREATE INDEX idx_projects_org ON projects(organization_id);
