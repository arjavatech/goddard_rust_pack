CREATE TABLE external_link_categories (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    school_id     UUID NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    name          VARCHAR NOT NULL,
    display_order INT NOT NULL DEFAULT 0,
    created_by    UUID REFERENCES users(id),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(school_id, name)
);
CREATE INDEX idx_ext_link_categories_school ON external_link_categories(school_id);

CREATE TABLE external_links (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    school_id     UUID NOT NULL REFERENCES schools(id) ON DELETE CASCADE,
    category_id   UUID NOT NULL REFERENCES external_link_categories(id) ON DELETE CASCADE,
    title         VARCHAR NOT NULL,
    url           TEXT NOT NULL,
    display_order INT NOT NULL DEFAULT 0,
    created_by    UUID REFERENCES users(id),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_external_links_school   ON external_links(school_id);
CREATE INDEX idx_external_links_category ON external_links(category_id);
