--! add_tag_to_todo (todo_id, tag_id)
INSERT INTO todo_tags (todo_id, tag_id)
VALUES (:todo_id, :tag_id)
ON CONFLICT (todo_id, tag_id) DO NOTHING;

--! remove_tag_from_todo (todo_id, tag_id)
DELETE FROM todo_tags
WHERE todo_id = :todo_id AND tag_id = :tag_id;

--! get_tags_by_todo
SELECT tags.id, tags.name, tags.created_at, tags.updated_at, todo_tags.todo_id
FROM tags
INNER JOIN todo_tags ON tags.id = todo_tags.tag_id
ORDER BY tags.name ASC;