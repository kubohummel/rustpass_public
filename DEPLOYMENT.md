# RustPass Deployment Guide

A comprehensive deployment system that containerizes the entire RustPass application stack. Even someone with questionable DevOps skills could execute this successfully.

## Overview

This deployment system includes:
- **Backend**: Rust-based API server running on HTTPS
- **Frontend**: WASM-based web application served via nginx
- **PostgreSQL**: Database with automatic schema initialization
- **Redis**: Session and cache management
- **Python Orchestrator**: Automated deployment script

## Prerequisites

Before attempting deployment (and potentially breaking everything), ensure you have:

1. **Docker** (version 20.10+)
   ```bash
   docker --version
   ```

2. **Docker Compose** (version 2.0+)
   ```bash
   docker compose version
   ```

3. **Python 3.8+** (for the deployment script)
   ```bash
   python3 --version
   ```

4. **OpenSSL** (for generating JWT keys)
   ```bash
   openssl version
   ```

5. **TLS Certificates** (for HTTPS backend)
   - Place certificates in `certs/backend.pem` and `certs/backend-key.pem`
   - Or generate self-signed certificates (see below)

## Quick Start

### Option 1: Deploy with Seed Data (Recommended for Testing)

This uses the pre-configured admin account from `db/init/03_seed.sql`:
- Email: `rustpass.bot@gmail.com`
- Password: `password` (hashed with Argon2)

```bash
./deploy.py --use-seed
```

### Option 2: Deploy with Custom Admin

This prompts you to create a custom system administrator:

```bash
./deploy.py
```

You'll be prompted for:
- First name
- Last name
- Email
- Password (minimum 8 characters)

## Deployment Script Options

```bash
./deploy.py [OPTIONS]

Options:
  --config CONFIG       Path to config file (default: config.json)
  --use-seed           Use seed data instead of creating new admin
  --no-cache           Build Docker images without cache (slower but cleaner)
  --foreground         Run containers in foreground (useful for debugging)
  -h, --help           Show help message
```

### Examples

```bash
# Standard deployment with custom admin
./deploy.py

# Use seed data with no-cache build
./deploy.py --use-seed --no-cache

# Deploy in foreground to see logs immediately
./deploy.py --foreground

# Use different config file
./deploy.py --config config.production.json
```

## What the Deployment Script Does

1. **Preflight Checks**
   - Verifies Docker and Docker Compose are installed
   - Checks for required configuration files

2. **Secrets Setup**
   - Creates `run/secrets` and `certs` directories
   - Generates RSA key pair for JWT signing
   - Verifies TLS certificates exist

3. **Image Building**
   - Builds backend Docker image (multi-stage Rust build)
   - Builds frontend Docker image (trunk + WASM compilation)
   - This takes several minutes due to Rust compilation

4. **Container Orchestration**
   - Starts PostgreSQL with health checks
   - Starts Redis with health checks
   - Starts backend (depends on healthy DB and Redis)
   - Starts frontend (depends on backend)

5. **Database Initialization**
   - Waits for PostgreSQL to be ready
   - Runs schema creation (`db/init/01_schema.sql`)
   - Runs index creation (`db/init/02_indexes.sql`)
   - Either:
     - Runs seed data (`db/init/03_seed.sql`), OR
     - Creates custom admin user via interactive prompt

6. **Success**
   - Displays service URLs and useful commands

## Services and Ports

After deployment, the following services are accessible:

| Service  | URL                        | Port |
|----------|----------------------------|------|
| Frontend | http://localhost:8080      | 8080 |
| Backend  | https://localhost:8888     | 8888 |
| Postgres | localhost:5432             | 5432 |
| Redis    | localhost:6379             | 6379 |

## Container Management

### View Logs

```bash
# All services
docker compose logs -f

# Specific service
docker compose logs -f backend
docker compose logs -f frontend
docker compose logs -f postgres
```

### Stop Containers

```bash
docker compose down
```

### Restart Containers

```bash
# Restart all
docker compose restart

# Restart specific service
docker compose restart backend
```

### Rebuild and Restart

```bash
docker compose up -d --build
```

### Remove Everything (including volumes)

```bash
docker compose down -v
```

## Generating TLS Certificates

If you don't have TLS certificates, generate self-signed ones:

```bash
# Create certs directory
mkdir -p certs

# Generate self-signed certificate (valid for 365 days)
openssl req -x509 -newkey rsa:4096 \
  -keyout certs/backend-key.pem \
  -out certs/backend.pem \
  -days 365 -nodes \
  -subj "/CN=localhost"
```

For production, obtain proper certificates from Let's Encrypt or your certificate authority.

## Configuration

The deployment uses `config.json` for all service configuration. Key sections:

### Database Configuration
```json
{
  "database": {
    "host": "postgres",  // Use container name in Docker network
    "port": 5432,
    "user": "postgres",
    "password": "postgres",
    "dbname": "rustpass"
  }
}
```

### Redis Configuration
```json
{
  "redis": {
    "host": "redis://:TvojaMamkaJePizda@redis:6379/"
  }
}
```

**Note**: When running in Docker, use container names (`postgres`, `redis`) instead of `localhost`.

## Troubleshooting

### Problem: Docker build fails

**Solution**: Check Docker daemon is running and you have sufficient disk space.

```bash
# Check Docker status
systemctl status docker

# Check disk space
df -h
```

### Problem: PostgreSQL won't start

**Solution**: Port 5432 might be in use. Stop local PostgreSQL:

```bash
# Linux
sudo systemctl stop postgresql

# Check what's using port 5432
sudo lsof -i :5432
```

### Problem: Backend can't connect to database

**Solution**: Verify configuration uses container names, not `localhost`:

```json
{
  "database": {
    "host": "postgres"  // Not "localhost"
  }
}
```

### Problem: Frontend can't reach backend

**Solution**: Check backend is running and healthy:

```bash
# Check backend logs
docker compose logs backend

# Test backend health endpoint
curl -k https://localhost:8888/health
```

### Problem: TLS certificate errors

**Solution**: Ensure certificates exist and are valid:

```bash
# Check certificate validity
openssl x509 -in certs/backend.pem -text -noout

# Verify private key matches certificate
openssl x509 -noout -modulus -in certs/backend.pem | openssl md5
openssl rsa -noout -modulus -in certs/backend-key.pem | openssl md5
```

### Problem: JWT signing fails

**Solution**: Ensure RSA keys exist:

```bash
# Check keys exist
ls -la run/secrets/jwt-*.pem

# Regenerate if missing
rm run/secrets/jwt-*.pem
./deploy.py
```

## Architecture

```
┌─────────────────┐
│    Frontend     │  (nginx + WASM on port 8080)
│   (Container)   │
└────────┬────────┘
         │ HTTPS
         ▼
┌─────────────────┐
│     Backend     │  (Rust Axum on port 8888)
│   (Container)   │
└────┬───────┬────┘
     │       │
     │       │
     ▼       ▼
┌─────────┐ ┌─────────┐
│Postgres │ │  Redis  │
│Container│ │Container│
└─────────┘ └─────────┘
```

All containers communicate via Docker network `rustpass-network`.

## Database Schema

Schema is automatically initialized from:
1. `db/init/01_schema.sql` - Tables and relationships
2. `db/init/02_indexes.sql` - Performance indexes
3. `db/init/03_seed.sql` - Seed data (if --use-seed flag used)

Tables include:
- `realm` - Multi-tenancy support
- `role` - User roles (SystemAdmin, Admin)
- `admin` - System administrators
- `user` - Application users
- `client` - OAuth clients
- `permission` - Fine-grained permissions

## Security Considerations

1. **Change Default Passwords**: The Redis password in `config.json` should be changed for production
2. **JWT Secrets**: Generate new JWT secrets, don't use defaults
3. **TLS Certificates**: Use proper certificates from a CA, not self-signed
4. **Database Passwords**: Change PostgreSQL password for production
5. **Secrets Management**: Consider using Docker secrets or external secret managers

## Performance Tuning

### Backend Resources

Adjust in `docker-compose.yml`:

```yaml
backend:
  deploy:
    resources:
      limits:
        cpus: '2'
        memory: 2G
```

### PostgreSQL Tuning

Create custom `postgresql.conf` and mount it:

```yaml
postgres:
  volumes:
    - ./postgresql.conf:/etc/postgresql/postgresql.conf
```

### Redis Tuning

Modify `redis.conf` for production workloads.

## Production Deployment

For production, consider:

1. **Use Production Config**
   ```bash
   ./deploy.py --config config.production.json
   ```

2. **Enable SSL/TLS Everywhere**
   - Proper certificates from Let's Encrypt
   - Enable Redis TLS
   - Configure HTTPS-only

3. **Set Up Monitoring**
   - Add Prometheus/Grafana
   - Configure log aggregation
   - Set up alerting

4. **Implement Backup Strategy**
   ```bash
   # Backup database
   docker exec postgres pg_dump -U postgres rustpass > backup.sql
   
   # Backup Redis
   docker exec redis redis-cli SAVE
   ```

5. **Use Environment-Specific Compose Files**
   ```bash
   docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d
   ```

## Development vs Production

| Aspect | Development | Production |
|--------|-------------|------------|
| Config | `config.json` | `config.production.json` |
| Certificates | Self-signed | CA-signed |
| Passwords | Default | Strong, unique |
| Logging | DEBUG | INFO/WARN |
| Volumes | Named | Bind mounts to backup location |

## Support

If deployment fails:
1. Check logs: `docker compose logs -f`
2. Verify prerequisites are installed
3. Ensure ports are not in use
4. Read error messages carefully (they're there for a reason)
5. Check this README again (you probably missed something)

## License

Whatever license this project uses. Check the repository.
