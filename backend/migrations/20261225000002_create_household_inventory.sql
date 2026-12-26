CREATE TABLE IF NOT EXISTS households (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    name       TEXT NOT NULL CHECK (char_length(btrim(name)) >= 1),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS household_members (
    household_id UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    user_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role         TEXT NOT NULL DEFAULT 'owner' CHECK (role IN ('owner', 'member')),
    joined_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (household_id, user_id)
);

CREATE INDEX IF NOT EXISTS idx_household_members_user_id ON household_members (user_id);

CREATE TABLE IF NOT EXISTS locations (
    id           UUID PRIMARY KEY DEFAULT uuidv7(),
    household_id UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    name         TEXT NOT NULL CHECK (char_length(btrim(name)) >= 1),
    sort_order   INTEGER NOT NULL DEFAULT 0,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_locations_household_id ON locations (household_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_locations_household_name_lower
    ON locations (household_id, LOWER(btrim(name)));

CREATE TABLE IF NOT EXISTS items (
    id           UUID PRIMARY KEY DEFAULT uuidv7(),
    household_id UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    location_id  UUID REFERENCES locations(id) ON DELETE SET NULL,
    name         TEXT NOT NULL CHECK (char_length(btrim(name)) >= 1),
    category     TEXT NOT NULL DEFAULT 'Khác',
    quantity     DOUBLE PRECISION NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    unit         TEXT NOT NULL DEFAULT 'cái' CHECK (char_length(btrim(unit)) >= 1),
    min_quantity DOUBLE PRECISION NOT NULL DEFAULT 1 CHECK (min_quantity >= 0),
    expires_at   DATE,
    note         TEXT NOT NULL DEFAULT '',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_items_household_id ON items (household_id);
CREATE INDEX IF NOT EXISTS idx_items_location_id ON items (location_id);
CREATE INDEX IF NOT EXISTS idx_items_expires_at ON items (household_id, expires_at)
    WHERE expires_at IS NOT NULL;
