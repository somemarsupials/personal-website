--! get_all_todos (user_id) : (completed_at?)
SELECT 
    todos.id,
    todos.name,
    todos.completed_at,
    todos.created_at,
    todos.updated_at
FROM todos
WHERE todos.user_id = :user_id
ORDER BY todos.created_at DESC;

--! get_todo_by_id (id, user_id) : (completed_at?)
SELECT 
    t.id,
    t.name,
    t.completed_at,
    t.created_at,
    t.updated_at
FROM todos t
WHERE t.id = :id AND t.user_id = :user_id;

--! create_todo (name, user_id) : (completed_at?)
INSERT INTO todos (name, user_id)
VALUES (:name, :user_id)
RETURNING id, name, completed_at, created_at, updated_at;

--! complete_todo (id, user_id)
UPDATE todos 
SET completed_at = NOW()
WHERE id = :id AND user_id = :user_id
RETURNING id, name, completed_at, created_at, updated_at;

--! uncomplete_todo (id, user_id) : (completed_at?)
UPDATE todos 
SET completed_at = NULL
WHERE id = :id AND user_id = :user_id
RETURNING id, name, completed_at, created_at, updated_at;

--! delete_todo (id, user_id)
DELETE FROM todos 
WHERE id = :id AND user_id = :user_id;