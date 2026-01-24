#!/usr/bin/env python3
"""
RustPass Deployment Script
==========================
A comprehensive deployment orchestrator that even a junior developer could execute.
Though I question whether they should be trusted with production systems.

Author: Someone with actual competence
"""

import argparse
import json
import os
import subprocess
import sys
import secrets
import string
from pathlib import Path
from typing import Dict, Optional, Tuple
import getpass


class DeploymentConfig:
    """Configuration handler that reads your questionable JSON config."""
    
    def __init__(self, config_path: str = "config.json"):
        self.config_path = Path(config_path)
        if not self.config_path.exists():
            self.fatal_error(f"Config file not found: {config_path}")
        
        with open(self.config_path, 'r') as f:
            self.config = json.load(f)
    
    def get_db_config(self) -> Dict:
        """Extract database configuration from your mess of a config file."""
        return self.config.get('database', {})
    
    def get_redis_config(self) -> Dict:
        """Extract Redis configuration - at least this part seems straightforward."""
        return self.config.get('redis', {})
    
    def fatal_error(self, message: str):
        """Exit with prejudice when things inevitably go wrong."""
        print(f"[FATAL] {message}", file=sys.stderr)
        sys.exit(1)


class DockerOrchestrator:
    """
    Docker container orchestration - because manually managing containers
    is apparently too complex for some people.
    """
    
    def __init__(self, config: DeploymentConfig):
        self.config = config
        self.project_root = Path.cwd()
    
    def check_docker(self) -> bool:
        """Verify Docker is installed and running. Basic prerequisite."""
        try:
            result = subprocess.run(
                ['docker', '--version'],
                capture_output=True,
                check=True
            )
            print(f"✓ Docker found: {result.stdout.decode().strip()}")
            return True
        except (subprocess.CalledProcessError, FileNotFoundError):
            print("✗ Docker not found or not running. Install Docker first.", file=sys.stderr)
            return False
    
    def check_docker_compose(self) -> bool:
        """Verify docker-compose exists. Another basic check."""
        try:
            result = subprocess.run(
                ['docker', 'compose', 'version'],
                capture_output=True,
                check=True
            )
            print(f"✓ Docker Compose found: {result.stdout.decode().strip()}")
            return True
        except (subprocess.CalledProcessError, FileNotFoundError):
            print("✗ Docker Compose not found.", file=sys.stderr)
            return False
    
    def build_images(self, no_cache: bool = False):
        """Build Docker images. This will take a while because of your dependencies."""
        print("\n[BUILD] Building Docker images...")
        print("This may take several minutes. Go get coffee or reconsider your architecture choices.")
        
        cache_flag = ['--no-cache'] if no_cache else []
        
        try:
            subprocess.run(
                ['docker', 'compose', 'build'] + cache_flag,
                check=True
            )
            print("✓ Docker images built successfully")
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to build Docker images: {e}")
    
    def start_containers(self, detached: bool = True):
        """Start all containers. The moment of truth."""
        print("\n[DEPLOY] Starting containers...")
        
        flags = ['-d'] if detached else []
        
        try:
            subprocess.run(
                ['docker', 'compose', 'up'] + flags,
                check=True
            )
            print("✓ Containers started successfully")
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to start containers: {e}")
    
    def stop_containers(self):
        """Stop containers gracefully. At least we can clean up properly."""
        print("\n[SHUTDOWN] Stopping containers...")
        try:
            subprocess.run(['docker', 'compose', 'down'], check=True)
            print("✓ Containers stopped")
        except subprocess.CalledProcessError as e:
            print(f"Warning: Failed to stop containers: {e}", file=sys.stderr)
    
    def show_logs(self, follow: bool = True):
        """Display container logs. Useful for debugging your inevitable mistakes."""
        flags = ['-f'] if follow else []
        try:
            subprocess.run(['docker', 'compose', 'logs'] + flags)
        except KeyboardInterrupt:
            print("\nLog streaming stopped")


class DatabaseInitializer:
    """
    Database initialization handler. Because apparently SQL is too hard
    for some people to execute manually.
    """
    
    def __init__(self, config: DeploymentConfig):
        self.config = config
        self.db_config = config.get_db_config()
    
    def wait_for_postgres(self, timeout: int = 30) -> bool:
        """Wait for PostgreSQL to be ready. Patience is a virtue."""
        print("\n[DATABASE] Waiting for PostgreSQL to be ready...")
        
        import time
        elapsed = 0
        while elapsed < timeout:
            try:
                result = subprocess.run(
                    [
                        'docker', 'exec', 'postgres',
                        'pg_isready', '-U', self.db_config.get('user', 'postgres')
                    ],
                    capture_output=True
                )
                if result.returncode == 0:
                    print("✓ PostgreSQL is ready")
                    return True
            except subprocess.CalledProcessError:
                pass
            
            time.sleep(2)
            elapsed += 2
            print(f"  Waiting... ({elapsed}s/{timeout}s)")
        
        print("✗ PostgreSQL failed to start in time", file=sys.stderr)
        return False
    
    def create_admin_user(self, first_name: str, last_name: str, email: str, password: str):
        """
        Create a system admin user with NULL realm_id (system-wide admin).
        """
        print(f"\n[DATABASE] Creating system admin: {first_name} {last_name} <{email}>")
        
        # Use the backend's password hasher
        try:
            # Build the password hasher if not already built
            print("  Building password hasher...")
            subprocess.run(
                ['cargo', 'build', '--release', '--example', 'hash_password'],
                check=True,
                capture_output=True
            )
            
            # Hash the password
            result = subprocess.run(
                ['./target/release/examples/hash_password'],
                input=password.encode(),
                capture_output=True,
                check=True
            )
            password_hash = result.stdout.decode().strip()
            
            # Create SQL to insert admin (no realm needed - system admin)
            sql = f"""
            SET search_path TO "main", public;
            
            -- Ensure roles exist
            INSERT INTO "role" (id, name, description)
            VALUES (1, 'SystemAdmin', 'Administrator with full system access')
            ON CONFLICT (id) DO NOTHING;
            
            -- Insert admin user with NULL realm_id (system-wide admin)
            INSERT INTO "admin" (role_id, email, password_hash, first_name, last_name, realm_id)
            VALUES (1, '{email}', '{password_hash}', '{first_name}', '{last_name}', NULL);
            """
            
            # Execute SQL
            subprocess.run(
                [
                    'docker', 'exec', '-i', 'postgres',
                    'psql', '-U', self.db_config.get('user', 'postgres'),
                    '-d', self.db_config.get('dbname', 'rustpass')
                ],
                input=sql.encode(),
                check=True
            )
            
            print(f"✓ System admin created: {email}")
            print("  No realm created - system-wide admin with NULL realm_id")
            
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to create admin user: {e}")
    
    def use_seed_data(self):
        """
        Load seed data into the database. This includes example clients, users, etc.
        """
        print("\n[DATABASE] Loading seed data...")
        
        try:
            with open('db/init/03_seed.sql', 'r') as f:
                seed_sql = f.read()
            
            subprocess.run(
                [
                    'docker', 'exec', '-i', 'postgres',
                    'psql', '-U', self.db_config.get('user', 'postgres'),
                    '-d', self.db_config.get('dbname', 'rustpass')
                ],
                input=seed_sql.encode(),
                check=True,
                capture_output=True
            )
            
            print("✓ Seed data loaded successfully")
            print("  Default admin: rustpass.bot@gmail.com / password")
            
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to load seed data: {e}", file=sys.stderr)
            if e.stderr:
                print(f"  Error: {e.stderr.decode()}", file=sys.stderr)
        except FileNotFoundError:
            print("✗ Seed file not found: db/init/03_seed.sql", file=sys.stderr)


class SecretManager:
    """
    Manages secrets and certificates. Because hardcoding secrets is amateur hour.
    """
    
    def __init__(self):
        self.secrets_dir = Path("run/secrets")
        self.certs_dir = Path("certs")
    
    def ensure_directories(self):
        """Create necessary directories. Basic file system hygiene."""
        self.secrets_dir.mkdir(parents=True, exist_ok=True)
        self.certs_dir.mkdir(parents=True, exist_ok=True)
    
    def generate_jwt_keys(self):
        """Generate RSA key pair for JWT signing. This should be obvious."""
        print("\n[SECRETS] Generating JWT RSA key pair...")
        
        private_key_path = self.secrets_dir / "jwt-private.pem"
        public_key_path = self.secrets_dir / "jwt-public.pem"
        
        if private_key_path.exists() and public_key_path.exists():
            print("  JWT keys already exist. Skipping generation.")
            return
        
        try:
            # Generate private key
            subprocess.run(
                [
                    'openssl', 'genrsa',
                    '-out', str(private_key_path),
                    '2048'
                ],
                check=True,
                capture_output=True
            )
            
            # Extract public key
            subprocess.run(
                [
                    'openssl', 'rsa',
                    '-in', str(private_key_path),
                    '-pubout',
                    '-out', str(public_key_path)
                ],
                check=True,
                capture_output=True
            )
            
            print(f"✓ JWT keys generated in {self.secrets_dir}")
            
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to generate JWT keys: {e}", file=sys.stderr)
            print("  Ensure OpenSSL is installed")
    
    def check_tls_certs(self) -> bool:
        """Verify TLS certificates exist. Required for HTTPS."""
        cert_path = Path("certs/backend.pem")
        key_path = Path("certs/backend-key.pem")
        
        if cert_path.exists() and key_path.exists():
            print("✓ TLS certificates found")
            return True
        else:
            print("✗ TLS certificates not found", file=sys.stderr)
            print(f"  Expected: {cert_path} and {key_path}")
            return False


class DeploymentOrchestrator:
    """
    Main orchestrator that ties everything together.
    Think of it as adult supervision for your deployment process.
    """
    
    def __init__(self, args):
        self.args = args
        self.config = DeploymentConfig(args.config)
        self.docker = DockerOrchestrator(self.config)
        self.db = DatabaseInitializer(self.config)
        self.secrets = SecretManager()
    
    def preflight_checks(self) -> bool:
        """Run preflight checks. Basic sanity verification."""
        print("=" * 60)
        print("RustPass Deployment - Preflight Checks")
        print("=" * 60)
        
        checks = [
            self.docker.check_docker(),
            self.docker.check_docker_compose(),
        ]
        
        return all(checks)
    
    def setup_secrets(self):
        """Initialize all secrets and certificates."""
        print("\n" + "=" * 60)
        print("Setting up secrets and certificates")
        print("=" * 60)
        
        self.secrets.ensure_directories()
        self.secrets.generate_jwt_keys()
        self.secrets.check_tls_certs()
    
    def deploy(self):
        """Execute full deployment. The main event."""
        if not self.preflight_checks():
            self.config.fatal_error("Preflight checks failed")
        
        self.setup_secrets()
        
        # Build images
        self.docker.build_images(no_cache=self.args.no_cache)
        
        # Start containers
        self.docker.start_containers(detached=not self.args.foreground)
        
        # Wait for database
        if not self.db.wait_for_postgres():
            self.config.fatal_error("Database failed to start")
        
        # Handle admin creation or seed data
        if self.args.use_seed:
            self.db.use_seed_data()
        else:
            self.prompt_admin_creation()
        
        self.print_success_message()
    
    def prompt_admin_creation(self):
        """Interactive prompt for admin creation. For users who can't read documentation."""
        print("\n" + "=" * 60)
        print("Create System Administrator")
        print("=" * 60)
        
        try:
            first_name = input("First name: ").strip()
            last_name = input("Last name: ").strip()
            email = input("Email: ").strip()
            
            while True:
                password = getpass.getpass("Password: ")
                password_confirm = getpass.getpass("Confirm password: ")
                
                if password == password_confirm:
                    if len(password) < 8:
                        print("Password must be at least 8 characters. Try again.")
                        continue
                    break
                else:
                    print("Passwords don't match. Try again.")
            
            self.db.create_admin_user(first_name, last_name, email, password)
            
        except KeyboardInterrupt:
            print("\n\nAdmin creation cancelled")
            sys.exit(1)
    
    def print_success_message(self):
        """Display success message. Assuming nothing went wrong."""
        print("\n" + "=" * 60)
        print("✓ Deployment Complete")
        print("=" * 60)
        print("\nServices are running:")
        print("  - Frontend:  http://localhost:8080")
        print("  - Backend:   https://localhost:8888")
        print("  - Postgres:  localhost:5432")
        print("  - Redis:     localhost:6379")
        print("\nUseful commands:")
        print("  View logs:     docker compose logs -f")
        print("  Stop:          docker compose down")
        print("  Restart:       docker compose restart")
        print("\nIf you encounter issues, read the logs. They're there for a reason.")


def main():
    """
    Entry point. Parse arguments and execute deployment.
    Even a monkey could follow this flow. Probably.
    """
    parser = argparse.ArgumentParser(
        description="RustPass deployment script - for those who need hand-holding",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  # Deploy with seed data (default admin)
  ./deploy.py --use-seed
  
  # Deploy with custom admin creation
  ./deploy.py
  
  # Deploy in foreground (see logs directly)
  ./deploy.py --foreground
  
  # Rebuild without cache
  ./deploy.py --no-cache
        """
    )
    
    parser.add_argument(
        '--config',
        default='config.json',
        help='Path to configuration file (default: config.json)'
    )
    
    parser.add_argument(
        '--use-seed',
        action='store_true',
        help='Use seed data from db/init/03_seed.sql instead of creating new admin'
    )
    
    parser.add_argument(
        '--no-cache',
        action='store_true',
        help='Build Docker images without cache (slower but cleaner)'
    )
    
    parser.add_argument(
        '--foreground',
        action='store_true',
        help='Run containers in foreground (useful for debugging)'
    )
    
    args = parser.parse_args()
    
    orchestrator = DeploymentOrchestrator(args)
    
    try:
        orchestrator.deploy()
    except KeyboardInterrupt:
        print("\n\nDeployment interrupted. Cleaning up...")
        orchestrator.docker.stop_containers()
        sys.exit(1)
    except Exception as e:
        print(f"\n[FATAL] Unexpected error: {e}", file=sys.stderr)
        import traceback
        traceback.print_exc()
        sys.exit(1)


if __name__ == '__main__':
    main()
