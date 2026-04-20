# LinChat

LinChat is a small real-time chat application built with a Rust backend and a Vite-powered frontend. It supports account login, chat rooms, live message updates, online presence, unread counts, and file attachments.

The project is split into three parts:

- `frontend`: a single-page chat UI built with plain HTML, CSS, and JavaScript.
- `chat_server`: the main REST API for auth, chats, messages, presence heartbeat, and file upload/download.
- `notify_server`: a Server-Sent Events service that streams database-driven chat, message, and presence updates to connected clients.

## Preview

### Sign In

![LinChat sign in page](docs/screenshots/login.png)

### Chat Room

![LinChat chat room](docs/screenshots/chat-room.png)

## Features

- Email and password authentication with JWT sessions.
- Account creation, sign in, sign out, and session restore in the browser.
- Create and join chats by chat id.
- Support for multiple chat types: `single`, `group`, `private_channel`, and `public_channel`.
- Message list with pagination for earlier messages.
- Unread count tracking per chat.
- Online presence heartbeat and live member status indicator.
- Real-time updates through Server-Sent Events.
- File upload support with image preview and attachment links.
- PostgreSQL-backed data model with triggers and `LISTEN/NOTIFY` for live events.
- Vercel-ready frontend build configuration.

## Architecture

```mermaid
flowchart LR
  Browser["Browser UI"] -->|REST: /api/*| ChatServer["chat_server<br/>Axum REST API"]
  Browser -->|SSE: /events| NotifyServer["notify_server<br/>SSE stream"]
  ChatServer -->|SQLx| Postgres["PostgreSQL"]
  NotifyServer -->|LISTEN/NOTIFY| Postgres
  ChatServer -->|uploaded files| Storage["File storage directory"]
```

`chat_server` handles the core application behavior: users, chats, messages, read state, presence heartbeat, and file storage. `notify_server` listens to PostgreSQL notification channels and pushes live events to the frontend over SSE.

## Tech Stack

- Rust 2024
- Axum
- Tokio
- SQLx
- PostgreSQL
- JWT authentication with Ed25519 keys
- Vite
- Plain HTML/CSS/JavaScript frontend
- Server-Sent Events for live updates

## Project Structure

```text
.
|-- chat_server/       # REST API, auth, chat/message models, file handlers
|-- notify_server/     # SSE service and PostgreSQL event listener
|-- frontend/          # Vite frontend
|-- migrations/        # PostgreSQL schema and trigger migrations
|-- docs/screenshots/  # README screenshots
|-- Cargo.toml         # Rust workspace
`-- vercel.json        # Frontend deployment configuration
```

## Local Development

### 1. Prepare PostgreSQL

Create a PostgreSQL database that matches the local config:

```bash
createdb chat1
```

The current local configs point to:

```text
postgres://linyz@localhost/chat1
```

Apply the SQL files in `migrations/` before starting the servers.

### 2. Configure JWT keys

JWT signing keys are loaded from environment variables. Do not commit real private keys to Git.

```bash
export CHAT_AUTH_PUBLIC_KEY="$(cat path/to/ed25519-public.pem)"
export CHAT_AUTH_PRIVATE_KEY="$(cat path/to/ed25519-private.pem)"
```

`DATABASE_URL` and `CHAT_BASE_DIR` can also be supplied through environment variables:

```bash
export DATABASE_URL="postgres://linyz@localhost/chat1"
export CHAT_BASE_DIR="/tmp/PRACTISE_CHAT"
```

### 3. Start the API server

```bash
cargo run -p chat_server
```

By default it listens on:

```text
http://127.0.0.1:6688
```

### 4. Start the notification server

```bash
cargo run -p notify_server
```

By default it listens on:

```text
http://127.0.0.1:6687
```

### 5. Start the frontend

```bash
cd frontend
npm install
npm run dev
```

The Vite dev server proxies:

- `/api/*` to `http://127.0.0.1:6688`
- `/events` to `http://127.0.0.1:6687`

## Deployment Notes

The frontend can be deployed as a static site on Vercel. The repository includes:

```json
{
  "installCommand": "npm install --prefix frontend",
  "buildCommand": "npm run build --prefix frontend",
  "outputDirectory": "frontend/dist"
}
```

For a complete public deployment, the Rust backend and PostgreSQL database also need to run on public infrastructure. The frontend alone can render the UI, but registration, login, messaging, file upload, and live updates require:

- a running `chat_server`
- a running `notify_server`
- a reachable PostgreSQL database
- a persistent upload directory or object storage
- Vercel rewrites from `/api/*` and `/events` to the backend services

## Storage Notes

Uploaded files are currently stored by `chat_server` under the configured `base_dir`.

```yaml
server:
  base_dir: "/tmp/PRACTISE_CHAT"
```

For production, use a persistent server directory such as `/var/lib/linchat/uploads`, a mounted volume, or object storage such as Cloudflare R2, S3, or Supabase Storage.

## Security Notes

The repository should not contain private keys, `.env` files, database passwords, or production service credentials. If a private key was committed before, treat that key as compromised and generate a new key pair before using the app again.

## Roadmap Ideas

- Move secrets and database URLs from YAML files into environment variables.
- Add production deployment configs for the Rust services.
- Add object storage support for uploaded files.
- Add automated integration tests for auth, chat creation, message delivery, and file upload.
