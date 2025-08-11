--! get_all_tags (user_id)
SELECT id, name, created_at, updated_at
FROM tags
WHERE user_id = :user_id
ORDER BY name ASC;

--! create_tag (name, user_id)
INSERT INTO tags (name, user_id)
VALUES (:name, :user_id)
ON CONFLICT (name, user_id) DO UPDATE SET name = EXCLUDED.name
RETURNING id, name, created_at, updated_at;

--! get_or_create_tag (name, user_id)
WITH inserted AS (
    INSERT INTO tags (name, user_id)
    VALUES (:name, :user_id)
    ON CONFLICT (name, user_id) DO NOTHING
    RETURNING id, name, created_at, updated_at
)
SELECT id, name, created_at, updated_at
FROM inserted
UNION ALL
SELECT id, name, created_at, updated_at
FROM tags
WHERE name = :name AND user_id = :user_id AND NOT EXISTS (SELECT 1 FROM inserted);

--! get_tag_by_id (id, user_id)
SELECT id, name, created_at, updated_at
FROM tags
WHERE id = :id AND user_id = :user_id;

--! delete_tag (id, user_id)
DELETE FROM tags
WHERE id = :id AND user_id = :user_id;