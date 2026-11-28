-- Add manual PDF upload support to offer_letters table
ALTER TABLE offer_letters
  ADD COLUMN IF NOT EXISTS is_manually_uploaded BOOLEAN NOT NULL DEFAULT FALSE,
  ADD COLUMN IF NOT EXISTS manually_uploaded_pdf_url TEXT;
