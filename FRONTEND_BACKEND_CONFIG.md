# Frontend & Backend Configuration

## The Current Situation

Your frontend is a **static WASM application** that runs entirely in the user's browser. The backend URL is **hardcoded** during the Rust compilation to WASM. This is a common pattern but has some implications you should understand.

## How It Works

### Backend URL Configuration

The backend URL is defined in [rustpass_src/frontend/src/utils/api.rs](rustpass_src/frontend/src/utils/api.rs):

```rust
const API_BASE_URL: &str = "https://localhost:8888";
```

This is compiled into the WASM binary. **It cannot be changed at runtime without rebuilding.**

### Frontend Hosting

The frontend is served by nginx on port **8080**. The frontend is accessible at:

- **Local development**: `http://localhost:8080`
- **Docker deployment**: `http://localhost:8080`
- **Remote server**: `http://<server-ip>:8080`

### Backend Access

The frontend makes HTTPS requests to the backend at `https://localhost:8888`. This works when:

1. **Local development**: Both frontend and backend are on the same machine
2. **Docker on localhost**: Both services are exposed on localhost ports
3. **Remote deployment**: **THIS WILL NOT WORK** - see below

## The Problem with Remote Deployment

If you deploy this to a remote server:

1. User accesses frontend at `http://your-server.com:8080`
2. Frontend loads in their browser
3. Frontend tries to make API calls to `https://localhost:8888`
4. **FAILS** - because `localhost` in the browser means the user's computer, not your server

## Solutions

### Option 1: Environment-Based Configuration (Recommended for Production)

Modify the frontend to read the backend URL from an environment variable during build:

```rust
// In utils/api.rs
const API_BASE_URL: &str = env!("BACKEND_URL", "https://localhost:8888");
```

Then build with:
```bash
BACKEND_URL=https://api.yourserver.com trunk build --release
```

Update the Dockerfile.frontend:
```dockerfile
ARG BACKEND_URL=https://localhost:8888
ENV BACKEND_URL=${BACKEND_URL}

# Build with environment variable
RUN BACKEND_URL=${BACKEND_URL} trunk build --release
```

### Option 2: Runtime Configuration via JavaScript

Create a `config.js` that's loaded before your WASM:

```javascript
// public/config.js
window.RUSTPASS_CONFIG = {
    backendUrl: window.location.protocol + '//' + window.location.hostname + ':8888'
};
```

Access it from Rust:
```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "RUSTPASS_CONFIG"])]
    static backendUrl: String;
}
```

### Option 3: Relative URLs (Recommended for Simple Deployments)

Use relative URLs and proxy the backend through nginx:

```rust
// In utils/api.rs
const API_BASE_URL: &str = "/api";
```

Update nginx.conf to proxy `/api` to backend:
```nginx
location /api/ {
    proxy_pass https://backend:8888/;
    proxy_set_header Host $host;
    proxy_set_header X-Real-IP $remote_addr;
}
```

### Option 4: Accept Current Limitation (Development Only)

Keep `localhost:8888` hardcoded. This works for:
- Local development
- Docker on local machine
- SSH tunneling to remote server

**Does NOT work for** direct remote browser access.

## Current Docker Deployment Behavior

With the current setup:

```
User's Browser
    ↓ http://localhost:8080
Frontend (nginx on Docker, port 8080)
    ↓ Downloads WASM to browser
User's Browser
    ↓ https://localhost:8888 (from browser)
Backend (Rust on Docker, port 8888)
```

**This works because both services are exposed on localhost ports.**

## Remote Server Deployment (Currently Broken)

If you deploy to a remote server without changes:

```
User's Browser (on user's computer)
    ↓ http://yourserver.com:8080
Frontend (nginx on server, port 8080)
    ↓ Downloads WASM to browser
User's Browser
    ↓ https://localhost:8888 (on user's computer!)
Backend (on yourserver.com:8888) ← NEVER REACHED
```

**This fails because localhost in the browser means the user's machine.**

## Recommended Fix

For a production-ready deployment, implement **Option 3** (Relative URLs with nginx proxy). This is the most flexible and secure approach.

Update your nginx.conf:

```nginx
http {
    # ... existing config ...

    server {
        listen 8080;
        server_name localhost;
        root /usr/share/nginx/html;
        index index.html;

        # Serve frontend
        location / {
            try_files $uri $uri/ /index.html;
        }

        # Proxy API requests to backend
        location /api/ {
            proxy_pass https://backend:8888/;
            proxy_ssl_verify off;  # For self-signed certs
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
        }
    }
}
```

Then update your frontend to use `/api` instead of `https://localhost:8888`.

## TLS Certificate Considerations

The frontend currently connects to `https://localhost:8888`. Browsers will complain about:

1. **Self-signed certificates**: You'll get security warnings
2. **Certificate hostname mismatch**: If accessing via IP or domain name

For development, users need to:
1. Accept the security warning once
2. Or visit `https://localhost:8888` directly first to accept the certificate
3. Or add the certificate to their trusted certificates

For production:
1. Use proper CA-signed certificates
2. Or use the nginx proxy approach (recommended)

## Summary

**Current behavior**: Frontend on `http://localhost:8080` calls backend at `https://localhost:8888`

**Works for**: Local development, Docker on local machine

**Doesn't work for**: Remote server deployments where users access via server IP/domain

**Fix**: Implement nginx proxying or environment-based backend URL configuration
