-- Migration 004: Classrooms & Enrollments
-- LMS-specific tables for EdTech

-- Classrooms within an organization
CREATE TABLE classrooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    org_id UUID REFERENCES organizations(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    grade_level VARCHAR(20),
    academic_year VARCHAR(10),
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(org_id, name)  -- Classroom names unique within org
);

CREATE INDEX idx_classrooms_org ON classrooms(org_id);

-- Classroom enrollments (students and teachers)
CREATE TABLE classroom_enrollments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID REFERENCES classrooms(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    role edtech_role NOT NULL,  -- 'teacher' or 'student'
    enrolled_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(classroom_id, user_id)
);

CREATE INDEX idx_classroom_enrollments_classroom ON classroom_enrollments(classroom_id);
CREATE INDEX idx_classroom_enrollments_user ON classroom_enrollments(user_id);
CREATE INDEX idx_classroom_enrollments_role ON classroom_enrollments(classroom_id, role);
