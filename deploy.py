#!/usr/bin/env python3
"""
RustPass Deployment Script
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
    
    def __init__(self, config_path: str = "config.json"):
        self.config_path = Path(config_path)
        if not self.config_path.exists():
            self.fatal_error(f"Config file not found: {config_path}")
        
        with open(self.config_path, 'r') as f:
            self.config = json.load(f)
    
    def get_db_config(self) -> Dict:
        return self.config.get('database', {})
    
    def get_redis_config(self) -> Dict:
        return self.config.get('redis', {})
    
    def fatal_error(self, message: str):
        """Exit with prejudice when things inevitably go wrong."""
        print(f"[FATAL] {message}", file=sys.stderr)
        sys.exit(1)


class DockerOrchestrator:
    
    def __init__(self, config: DeploymentConfig):
        self.config = config
        self.project_root = Path.cwd()
    
    def check_docker(self) -> bool:
        try:
            subprocess.run(
                ['docker', '--version'],
                capture_output=True,
                check=True
            )
            return True
        except (subprocess.CalledProcessError, FileNotFoundError):
            print("✗ Docker not found", file=sys.stderr)
            return False
    
    def check_docker_compose(self) -> bool:
        try:
            subprocess.run(
                ['docker', 'compose', 'version'],
                capture_output=True,
                check=True
            )
            return True
        except (subprocess.CalledProcessError, FileNotFoundError):
            print("✗ Docker Compose not found", file=sys.stderr)
            return False
    
    def build_images(self, no_cache: bool = False):
        print("\n[BUILD] Building images...")
        
        cache_flag = ['--no-cache'] if no_cache else []
        
        try:
            subprocess.run(
                ['docker', 'compose', 'build'] + cache_flag,
                check=True
            )
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to build images: {e}")
    
    def start_containers(self, detached: bool = True):
        flags = ['-d'] if detached else []
        
        try:
            subprocess.run(
                ['docker', 'compose', 'up'] + flags,
                check=True
            )
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to start containers: {e}")
    
    def stop_containers(self):
        try:
            subprocess.run(['docker', 'compose', 'down'], check=True)
        except subprocess.CalledProcessError as e:
            print(f"Failed to stop containers: {e}", file=sys.stderr)
    
    def show_logs(self, follow: bool = True):
        flags = ['-f'] if follow else []
        try:
            subprocess.run(['docker', 'compose', 'logs'] + flags)
        except KeyboardInterrupt:
            pass


class DatabaseInitializer:
    
    def __init__(self, config: DeploymentConfig):
        self.config = config
        self.db_config = config.get_db_config()
    
    def wait_for_postgres(self, timeout: int = 30) -> bool:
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
                    return True
            except subprocess.CalledProcessError:
                pass
            
            time.sleep(2)
            elapsed += 2
        
        print("✗ PostgreSQL timeout", file=sys.stderr)
        return False
    
    def create_admin_user(self, first_name: str, last_name: str, email: str, password: str):
        try:
            subprocess.run(
                ['cargo', 'build', '--release', '--example', 'hash_password'],
                check=True,
                capture_output=True
            )
            
            result = subprocess.run(
                ['./target/release/examples/hash_password'],
                input=password.encode(),
                capture_output=True,
                check=True
            )
            password_hash = result.stdout.decode().strip()
            
            sql = f"""
            SET search_path TO "main", public;
            
            INSERT INTO "role" (id, name, description)
            VALUES (1, 'SystemAdmin', 'Administrator with full system access'),
                    (2, 'Admin', 'Administrator with realm-level access')
            ON CONFLICT (id) DO NOTHING;
            
            INSERT INTO "admin" (role_id, email, password_hash, first_name, last_name, realm_id)
            VALUES (1, '{email}', '{password_hash}', '{first_name}', '{last_name}', NULL)
            ON CONFLICT (email) DO NOTHING;
            """
            
            subprocess.run(
                [
                    'docker', 'exec', '-i', 'postgres',
                    'psql', '-U', self.db_config.get('user', 'postgres'),
                    '-d', self.db_config.get('dbname', 'rustpass')
                ],
                input=sql.encode(),
                check=True
            )
            
            print(f"✓ Admin created: {email}")
            
        except subprocess.CalledProcessError as e:
            self.config.fatal_error(f"Failed to create admin: {e}")
    
    def use_seed_data(self):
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
            
            print("✓ Seed data loaded (rustpass.bot@gmail.com / password)")
            
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to load seed data: {e}", file=sys.stderr)
        except FileNotFoundError:
            print("✗ Seed file not found", file=sys.stderr)


class SecretManager:
    
    def __init__(self):
        self.secrets_dir = Path("run/secrets")
        self.certs_dir = Path("certs")
    
    def ensure_directories(self):
        self.secrets_dir.mkdir(parents=True, exist_ok=True)
        self.certs_dir.mkdir(parents=True, exist_ok=True)
    
    def generate_jwt_keys(self):
        private_key_path = self.secrets_dir / "jwt-private.pem"
        public_key_path = self.secrets_dir / "jwt-public.pem"
        
        if private_key_path.exists() and public_key_path.exists():
            return
        
        try:
            subprocess.run(
                [
                    'openssl', 'genrsa',
                    '-out', str(private_key_path),
                    '2048'
                ],
                check=True,
                capture_output=True
            )
            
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
            
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to generate JWT keys: {e}", file=sys.stderr)
    
    def generate_tls_certs(self):
        cert_path = self.certs_dir / "backend.pem"
        key_path = self.certs_dir / "backend-key.pem"
        
        if cert_path.exists() and key_path.exists():
            return
        
        try:
            subprocess.run(
                [
                    'openssl', 'req', '-x509',
                    '-newkey', 'rsa:4096',
                    '-keyout', str(key_path),
                    '-out', str(cert_path),
                    '-days', '365',
                    '-nodes',
                    '-subj', '/CN=localhost'
                ],
                check=True,
                capture_output=True
            )
            
        except subprocess.CalledProcessError as e:
            print(f"✗ Failed to generate TLS certificates: {e}", file=sys.stderr)


class DeploymentOrchestrator:
    
    def __init__(self, args):
        self.args = args
        self.config = DeploymentConfig(args.config)
        self.docker = DockerOrchestrator(self.config)
        self.db = DatabaseInitializer(self.config)
        self.secrets = SecretManager()
    
    def preflight_checks(self) -> bool:
        checks = [
            self.docker.check_docker(),
            self.docker.check_docker_compose(),
        ]
        
        return all(checks)
    
    def setup_secrets(self):
        self.secrets.ensure_directories()
        self.secrets.generate_jwt_keys()
        self.secrets.generate_tls_certs()
    
    def deploy(self):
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
        print("\nCreate admin:")
        
        try:
            first_name = input("First name: ").strip()
            last_name = input("Last name: ").strip()
            email = input("Email: ").strip()
            
            while True:
                password = getpass.getpass("Password: ")
                password_confirm = getpass.getpass("Confirm: ")
                
                if password == password_confirm:
                    if len(password) < 8:
                        print("Password must be at least 8 characters")
                        continue
                    break
                else:
                    print("Passwords don't match")
            
            self.db.create_admin_user(first_name, last_name, email, password)
            
        except KeyboardInterrupt:
            print("\nCancelled")
            sys.exit(1)
    
    def print_success_message(self):
        print("\n✓ Deployment complete")
        print("  Frontend:  http://localhost:8080")
        print("  Backend:   https://localhost:8888")


def main():
    parser = argparse.ArgumentParser(
        description="RustPass deployment script",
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
        print("\nInterrupted")
        orchestrator.docker.stop_containers()
        sys.exit(1)
    except Exception as e:
        print(f"\n[FATAL] {e}", file=sys.stderr)
        import traceback
        traceback.print_exc()
        sys.exit(1)


if __name__ == '__main__':
    main()
