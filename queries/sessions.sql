--! create_session (id, data, expiry_date, user_id?) : (user_id?)
INSERT INTO sessions (id, data, expiry_date, user_id)
VALUES (:id, :data, :expiry_date, :user_id)
RETURNING id, data, expiry_date, user_id, created_at, updated_at;

--! load_session (id) : (user_id?)
SELECT id, data, expiry_date, user_id, created_at, updated_at
FROM sessions
WHERE id = :id AND expiry_date > NOW();

--! save_session (id, data, expiry_date, user_id?) : (user_id?)
INSERT INTO sessions (id, data, expiry_date, user_id)
VALUES (:id, :data, :expiry_date, :user_id)
ON CONFLICT (id) DO UPDATE SET
    data = EXCLUDED.data,
    expiry_date = EXCLUDED.expiry_date,
    user_id = EXCLUDED.user_id,
    updated_at = NOW()
RETURNING id, data, expiry_date, user_id, created_at, updated_at;

--! delete_session (id)
DELETE FROM sessions
WHERE id = :id;

--! cleanup_expired_sessions
DELETE FROM sessions
WHERE expiry_date <= NOW();

--! get_sessions_by_user (user_id) : (user_id?)
SELECT id, data, expiry_date, user_id, created_at, updated_at
FROM sessions
WHERE user_id = :user_id AND expiry_date > NOW()
ORDER BY created_at DESC;
