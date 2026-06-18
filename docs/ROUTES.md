# Routes

## Users

```sql
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(32) UNIQUE NOT NULL,
    password_hash BIT(256) NOT NULL
);
```

- `POST /users`: Create a new user. Expects a JSON body with `username` and `password`. Returns the created user without the password_hash field.
- `GET /users?limit=:limit&offset=:offset`: Retrieve a list of all users. Returns an array of users without the password_hash field, with pagination support using `limit` and `offset` query parameters.
- `GET /users/:username`: Retrieve a user by username. Returns the user without the password_hash field.
- `PUT /users/:user_id`: Update a user by ID. Expects a JSON body with optional `username` and `password`. Returns the updated user without the password_hash field.
- `DELETE /users/:user_id`: Delete a user by ID. Returns a success message.

## Sessions

```sql
CREATE TABLE sessions (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    secret BIt(256) NOT NULL,
);
```

- `POST /sessions`: Create a new session (login). Expects a JSON body with `username` and `password`. Returns a JWT token if credentials are valid.
- `DELETE /sessions`: Delete the current session (logout). Requires authentication via JWT token.
- `GET /sessions/:session_id`: Retrieve session information by session ID. Requires authentication via JWT token.
- `HEAD /sessions/:session_id`: Check if a session is valid by session ID. Requires authentication via JWT token. Returns 200 OK if valid, 401 Unauthorized if invalid.

## Chats

```sql
CREATE TABLE chats (
    id SERIAL PRIMARY KEY,
    name VARCHAR(32) NOT NULL,
);
```

- `POST /chats`: Create a new chat. Expects a JSON body with `name`. Returns the created chat.
- `GET /chats?limit=:limit&offset=:offset`: Retrieve a list of all chats. Returns an array of chats with pagination support using `limit` and `offset` query parameters.
- `GET /chats/:chat_id`: Retrieve a chat by ID. Returns the chat.
- `DELETE /chats/:chat_id`: Delete a chat by ID. Returns a success message.

## Chat Users

```sql
CREATE TABLE chat_users (
    chat_id INTEGER NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    PRIMARY KEY (chat_id, user_id)
);
```

- `POST /chats/:chat_id/users`: Add a user to a chat. Expects a JSON body with `user_id`. Returns the updated chat with its users.
- `DELETE /chats/:chat_id/users/:user_id`: Remove a user from a chat. Returns a success message.

## Messages

```sql
CREATE TABLE messages (
    id SERIAL PRIMARY KEY,
    chat_id INTEGER NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content VARCHAR(32) NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

- `POST /chats/:chat_id/messages`: Send a message in a chat. Expects a JSON body with `content`. Returns the created message.
- `GET /chats/:chat_id/messages`: Retrieve all messages in a chat. Returns an array of messages.
- `GET /chats/:chat_id/messages/:message_id`: Retrieve a message by ID in a chat. Returns the message.
- `DELETE /chats/:chat_id/messages/:message_id`: Delete a message by ID in a chat. Returns a success message.
- `WS /chats/:chat_id/ws`: WebSocket endpoint for real-time messaging in a chat. Requires authentication via JWT token. Clients can receive new messages in real-time.
