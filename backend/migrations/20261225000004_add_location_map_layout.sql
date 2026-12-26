ALTER TABLE locations
    ADD COLUMN IF NOT EXISTS floor     INTEGER NOT NULL DEFAULT 1 CHECK (floor >= 1 AND floor <= 20),
    ADD COLUMN IF NOT EXISTS map_x     INTEGER CHECK (map_x IS NULL OR (map_x >= 0 AND map_x < 12)),
    ADD COLUMN IF NOT EXISTS map_y     INTEGER CHECK (map_y IS NULL OR (map_y >= 0 AND map_y < 12)),
    ADD COLUMN IF NOT EXISTS map_w     INTEGER NOT NULL DEFAULT 2 CHECK (map_w >= 1 AND map_w <= 12),
    ADD COLUMN IF NOT EXISTS map_h     INTEGER NOT NULL DEFAULT 2 CHECK (map_h >= 1 AND map_h <= 12),
    ADD COLUMN IF NOT EXISTS map_color TEXT NOT NULL DEFAULT 'indigo';

-- Backfill starter Floor 1 positions for the 6 default locations when unplaced
UPDATE locations SET map_x = 0, map_y = 0, map_w = 2, map_h = 2, map_color = 'sky'    WHERE map_x IS NULL AND name = 'Tủ lạnh';
UPDATE locations SET map_x = 2, map_y = 0, map_w = 2, map_h = 2, map_color = 'cyan'   WHERE map_x IS NULL AND name = 'Ngăn đá';
UPDATE locations SET map_x = 4, map_y = 0, map_w = 4, map_h = 2, map_color = 'amber'  WHERE map_x IS NULL AND name = 'Tủ bếp';
UPDATE locations SET map_x = 0, map_y = 2, map_w = 3, map_h = 2, map_color = 'teal'   WHERE map_x IS NULL AND name = 'Nhà tắm';
UPDATE locations SET map_x = 3, map_y = 2, map_w = 2, map_h = 2, map_color = 'rose'   WHERE map_x IS NULL AND name = 'Tủ thuốc';
UPDATE locations SET map_x = 5, map_y = 2, map_w = 3, map_h = 2, map_color = 'indigo' WHERE map_x IS NULL AND name = 'Kho';
