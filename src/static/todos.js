/**
 * @param {number} todoId
 * @param {string} action
 * @returns {Promise<void>}
 */
async function toggleTodoCompletion(todoId, action) {
  try {
    const response = await fetch(`/todos/${todoId}/${action}`, {
      method: "PUT",
      headers: {
        "Content-Type": "application/json",
      },
    });

    if (!response.ok) {
      alert("Failed to update todo. Please try again.");
    }

    window.location.href = response.location ?? "/todos";
  } catch (error) {
    alert("An error occurred. Please try again.");
  }
}

/**
 * @param {number} todoId
 * @returns {Promise<void>}
 */
async function deleteTodo(todoId) {
  try {
    const response = await fetch(`/todos/${todoId}`, {
      method: "DELETE",
    });

    if (!response.ok) {
      alert("Failed to delete todo. Please try again.");
    }

    window.location.href = response.location ?? "/todos";
  } catch (error) {
    alert("An error occurred. Please try again.");
  }
}

/**
 * @param {number} todoId
 * @returns {Promise<void>}
 */
function completeTodo(todoId) {
  toggleTodoCompletion(todoId, "complete");
}

/**
 * @param {number} todoId
 * @returns {Promise<void>}
 */
function uncompleteTodo(todoId) {
  toggleTodoCompletion(todoId, "uncomplete");
}

/**
 * Selects an existing tag from the dropdown and fills the input
 */
function selectExistingTag() {
  const select = document.getElementById("existing-tags");
  const input = document.getElementById("new-tag-input");

  if (select.value) {
    input.value = select.value;
  }
}

/**
 * @param {number} todoId
 * @param {number} tagId
 * @returns {Promise<void>}
 */
async function removeTagFromTodo(todoId, tagId) {
  try {
    const response = await fetch(`/todos/${todoId}/tags/${tagId}`, {
      method: "DELETE",
    });

    if (!response.ok) {
      alert("Failed to remove tag. Please try again.");
      return;
    }

    window.location.href = response.location ?? `/todos/${todoId}`;
  } catch (error) {
    alert("An error occurred while removing the tag. Please try again.");
  }
}
