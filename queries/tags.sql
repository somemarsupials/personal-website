--! get_all_tags
SELECT id, name, created_at, updated_at
FROM tags
ORDER BY name ASC;

--! create_tag
INSERT INTO tags (name)
VALUES ($1)
ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
RETURNING id, name, created_at, updated_at;

--! get_or_create_tag (name)
WITH inserted AS (
    INSERT INTO tags (name)
    VALUES (:name)
    ON CONFLICT (name) DO NOTHING
    RETURNING id, name, created_at, updated_at
)
SELECT id, name, created_at, updated_at
FROM inserted
UNION ALL
SELECT id, name, created_at, updated_at
FROM tags
WHERE name = :name AND NOT EXISTS (SELECT 1 FROM inserted);

--! get_tag_by_id
SELECT id, name, created_at, updated_at
FROM tags
WHERE id = $1;

--! delete_tag
DELETE FROM tags
WHERE id = $1;