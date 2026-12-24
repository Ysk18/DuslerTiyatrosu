-- When the password was last set (W-ACCOUNT-01). NULL: no password, or set before this column.
ALTER TABLE identity.users ADD COLUMN password_changed_at timestamptz;
