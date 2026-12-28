-- Add profile picture URL to users table (optional field)
ALTER TABLE users ADD COLUMN IF NOT EXISTS profile_pic_url TEXT;
