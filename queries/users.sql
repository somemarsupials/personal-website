--! create_user (id, username, passkeys)
INSERT INTO users (id, username, passkeys)
VALUES (:id, :username, :passkeys)
RETURNING id, username, passkeys, created_at, updated_at;

--! get_user_by_id (id)
SELECT id, username, passkeys, created_at, updated_at
FROM users
WHERE id = :id;

--! get_user_by_username (username)
SELECT id, username, passkeys, created_at, updated_at
FROM users
WHERE username = :username;
