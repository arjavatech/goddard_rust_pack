-- Migration 059: Rename validity_period_months → validity_period_value + add unit column
-- Allows admins to specify validity in days, months, or years.

ALTER TABLE document_requests
  RENAME COLUMN validity_period_months TO validity_period_value;

ALTER TABLE document_requests
  ADD COLUMN IF NOT EXISTS validity_period_unit VARCHAR(10) DEFAULT 'months'
    CHECK (validity_period_unit IN ('days', 'months', 'years'));

-- Backfill: any existing rows with a value were always months
UPDATE document_requests
  SET validity_period_unit = 'months'
  WHERE validity_period_value IS NOT NULL;

COMMENT ON COLUMN document_requests.validity_period_value
  IS 'Numeric part of validity period (e.g., 6 for "6 months").';
COMMENT ON COLUMN document_requests.validity_period_unit
  IS 'Unit of validity period: days, months, or years.';
