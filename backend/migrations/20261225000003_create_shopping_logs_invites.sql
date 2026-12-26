CREATE TABLE IF NOT EXISTS shopping_items (
    id           UUID PRIMARY KEY DEFAULT uuidv7(),
    household_id UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    item_id      UUID REFERENCES items(id) ON DELETE SET NULL,
    name         TEXT NOT NULL CHECK (char_length(btrim(name)) >= 1),
    quantity     DOUBLE PRECISION NOT NULL DEFAULT 1 CHECK (quantity > 0),
    unit         TEXT NOT NULL DEFAULT 'cái' CHECK (char_length(btrim(unit)) >= 1),
    is_checked   BOOLEAN NOT NULL DEFAULT FALSE,
    note         TEXT NOT NULL DEFAULT '',
    created_by   UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_shopping_items_household_id ON shopping_items (household_id);
CREATE INDEX IF NOT EXISTS idx_shopping_items_item_id ON shopping_items (item_id);
CREATE INDEX IF NOT EXISTS idx_shopping_items_created_by ON shopping_items (created_by);

CREATE TABLE IF NOT EXISTS stock_logs (
    id             UUID PRIMARY KEY DEFAULT uuidv7(),
    household_id   UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    item_id        UUID REFERENCES items(id) ON DELETE SET NULL,
    item_name      TEXT NOT NULL,
    unit           TEXT NOT NULL,
    delta          DOUBLE PRECISION NOT NULL,
    quantity_after DOUBLE PRECISION NOT NULL,
    reason         TEXT NOT NULL CHECK (reason IN ('created', 'purchased', 'used', 'adjusted', 'expired', 'deleted')),
    actor_id       UUID REFERENCES users(id) ON DELETE SET NULL,
    actor_nickname TEXT NOT NULL,
    note           TEXT NOT NULL DEFAULT '',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_stock_logs_household_created
    ON stock_logs (household_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_stock_logs_item_id ON stock_logs (item_id);
CREATE INDEX IF NOT EXISTS idx_stock_logs_actor_id ON stock_logs (actor_id);

CREATE TABLE IF NOT EXISTS household_invites (
    code         TEXT PRIMARY KEY,
    household_id UUID NOT NULL REFERENCES households(id) ON DELETE CASCADE,
    created_by   UUID REFERENCES users(id) ON DELETE SET NULL,
    expires_at   TIMESTAMPTZ NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_household_invites_household_id ON household_invites (household_id);
CREATE INDEX IF NOT EXISTS idx_household_invites_expires_at ON household_invites (expires_at);
CREATE INDEX IF NOT EXISTS idx_household_invites_created_by ON household_invites (created_by);
