-- Migration 003: Organizations & Multi-Tenancy
-- B2B Organizations with RBAC

-- EdTech-specific role hierarchy
CREATE TYPE edtech_role AS ENUM (
    'student',       -- Learner
    'teacher',       -- Can manage courses, grade students
    'school_admin',  -- School-level admin
    'super_admin'    -- Platform owner
);

-- B2B Organizations
CREATE TABLE organizations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(100) UNIQUE NOT NULL,
    verified_domains TEXT[],  -- Auto-join domains
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Organization Membership with Roles
CREATE TABLE org_memberships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    org_id UUID REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    role VARCHAR(50) NOT NULL DEFAULT 'member',
    edtech_role edtech_role NOT NULL DEFAULT 'student',
    permissions TEXT[] DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(org_id, user_id)
);

CREATE INDEX idx_org_memberships_user ON org_memberships(user_id);
CREATE INDEX idx_org_memberships_org ON org_memberships(org_id);
CREATE INDEX idx_org_memberships_role ON org_memberships(org_id, edtech_role);

-- Add FK to sessions now that organizations exists
ALTER TABLE sessions 
ADD CONSTRAINT fk_sessions_org 
FOREIGN KEY (org_id) REFERENCES organizations(id) ON DELETE SET NULL;

CREATE INDEX idx_sessions_org ON sessions(org_id);
