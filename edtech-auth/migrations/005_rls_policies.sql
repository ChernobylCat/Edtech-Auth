-- Migration 005: Row-Level Security (Defense in Depth)
-- 🔒 SECURITY: RLS policies for tenant isolation

-- Enable RLS on tenant-scoped tables
ALTER TABLE classrooms ENABLE ROW LEVEL SECURITY;
ALTER TABLE classroom_enrollments ENABLE ROW LEVEL SECURITY;
ALTER TABLE org_memberships ENABLE ROW LEVEL SECURITY;

-- Function to get current org from session
CREATE OR REPLACE FUNCTION current_org_id() RETURNS UUID AS $$
BEGIN
    RETURN NULLIF(current_setting('app.current_org_id', true), '')::UUID;
EXCEPTION
    WHEN OTHERS THEN
        RETURN NULL;
END;
$$ LANGUAGE plpgsql STABLE;

-- Classrooms: Only visible within current org
CREATE POLICY classroom_tenant_isolation ON classrooms
    FOR ALL
    USING (org_id = current_org_id());

-- Classroom enrollments: Only visible for classrooms in current org
CREATE POLICY enrollment_tenant_isolation ON classroom_enrollments
    FOR ALL
    USING (
        classroom_id IN (
            SELECT id FROM classrooms WHERE org_id = current_org_id()
        )
    );

-- Org memberships: Users can see their own memberships, admins can see org memberships
CREATE POLICY membership_user_view ON org_memberships
    FOR SELECT
    USING (
        user_id = NULLIF(current_setting('app.current_user_id', true), '')::UUID
        OR org_id = current_org_id()
    );

CREATE POLICY membership_admin_manage ON org_memberships
    FOR ALL
    USING (org_id = current_org_id())
    WITH CHECK (org_id = current_org_id());

-- Grant app user access (RLS will filter)
-- Note: Replace 'app_user' with your actual database role
-- GRANT SELECT, INSERT, UPDATE, DELETE ON classrooms TO app_user;
-- GRANT SELECT, INSERT, UPDATE, DELETE ON classroom_enrollments TO app_user;
-- GRANT SELECT, INSERT, UPDATE, DELETE ON org_memberships TO app_user;

COMMENT ON POLICY classroom_tenant_isolation ON classrooms IS 
    'Ensures users can only access classrooms within their current organization';
