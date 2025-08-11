--! get_all_todos : (completed_at?)
SELECT 
    todos.id,
    todos.name,
    todos.completed_at,
    todos.created_at,
    todos.updated_at
FROM todos
ORDER BY todos.created_at DESC;

--! get_todo_by_id (id) : (completed_at?)
SELECT 
    t.id,
    t.name,
    t.completed_at,
    t.created_at,
    t.updated_at
FROM todos t
WHERE t.id = :id;

--! create_todo (name) : (completed_at?)
INSERT INTO todos (name)
VALUES (:name)
RETURNING id, name, completed_at, created_at, updated_at;

--! complete_todo (id)
UPDATE todos 
SET completed_at = NOW()
WHERE id = :id
RETURNING id, name, completed_at, created_at, updated_at;

--! uncomplete_todo (id) : (completed_at?)
UPDATE todos 
SET completed_at = NULL
WHERE id = :id
RETURNING id, name, completed_at, created_at, updated_at;

--! delete_todo (id)
DELETE FROM todos 
WHERE id = :id;