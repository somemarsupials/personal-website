--! add_tag_to_todo (todo_id, tag_id, user_id)
INSERT INTO todo_tags (todo_id, tag_id)
SELECT :todo_id, :tag_id
WHERE EXISTS (
    SELECT 1 FROM todos WHERE id = :todo_id AND user_id = :user_id
) AND EXISTS (
    SELECT 1 FROM tags WHERE id = :tag_id AND user_id = :user_id
)
ON CONFLICT (todo_id, tag_id) DO NOTHING;

--! remove_tag_from_todo (todo_id, tag_id, user_id)
DELETE FROM todo_tags
WHERE todo_id = :todo_id AND tag_id = :tag_id
AND EXISTS (
    SELECT 1 FROM todos WHERE id = :todo_id AND user_id = :user_id
) AND EXISTS (
    SELECT 1 FROM tags WHERE id = :tag_id AND user_id = :user_id
);

--! get_tags_by_todo (user_id)
SELECT tags.id, tags.name, tags.created_at, tags.updated_at, todo_tags.todo_id
FROM tags
INNER JOIN todo_tags ON tags.id = todo_tags.tag_id
INNER JOIN todos ON todo_tags.todo_id = todos.id
WHERE todos.user_id = :user_id
ORDER BY tags.name ASC;