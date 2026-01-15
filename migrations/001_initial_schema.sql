CREATE TABLE IF NOT EXISTS forms (id UUID PRIMARY KEY, name VARCHAR(255) NOT NULL, description TEXT, slug VARCHAR(255) UNIQUE NOT NULL, fields JSONB NOT NULL DEFAULT '[]', settings JSONB DEFAULT '{}', status VARCHAR(50) DEFAULT 'active', submission_count INTEGER DEFAULT 0, created_at TIMESTAMPTZ DEFAULT NOW(), updated_at TIMESTAMPTZ DEFAULT NOW());
CREATE TABLE IF NOT EXISTS submissions (id UUID PRIMARY KEY, form_id UUID NOT NULL REFERENCES forms(id) ON DELETE CASCADE, data JSONB NOT NULL, metadata JSONB DEFAULT '{}', created_at TIMESTAMPTZ DEFAULT NOW());
CREATE INDEX idx_submissions_form ON submissions(form_id);
CREATE INDEX idx_forms_slug ON forms(slug);
