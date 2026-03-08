#!/bin/bash
# RustPass Deployment Helper
# Quick commands for common deployment operations

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

show_help() {
    cat << EOF
RustPass Deployment Helper
==========================

Usage: ./deploy.sh [COMMAND]

Commands:
    deploy              Full deployment with custom admin creation
    deploy-seed         Deploy using seed data
    start               Start existing containers
    stop                Stop all containers
    restart             Restart all containers
    logs                Show logs (follow mode)
    logs-backend        Show backend logs only
    logs-frontend       Show frontend logs only
    logs-db             Show database logs only
    build               Rebuild Docker images
    clean               Stop and remove all containers and volumes
    status              Show container status
    shell-backend       Open shell in backend container
    shell-db            Open PostgreSQL shell
    backup-db           Backup database to backup.sql
    restore-db          Restore database from backup.sql
    help                Show this help message

Examples:
    ./deploy.sh deploy          # Full deployment
    ./deploy.sh logs            # View all logs
    ./deploy.sh shell-db        # Access database
    ./deploy.sh backup-db       # Backup database

EOF
}

case "${1:-help}" in
    deploy)
        echo "Deploying RustPass with custom admin..."
        python3 deploy.py
        ;;
    
    deploy-seed)
        echo "Deploying RustPass with seed data..."
        python3 deploy.py --use-seed
        ;;
    
    start)
        echo "Starting containers..."
        docker compose up -d
        ;;
    
    stop)
        echo "Stopping containers..."
        docker compose down
        ;;
    
    restart)
        echo "Restarting containers..."
        docker compose restart
        ;;
    
    logs)
        echo "Showing logs (Ctrl+C to exit)..."
        docker compose logs -f
        ;;
    
    logs-backend)
        echo "Showing backend logs (Ctrl+C to exit)..."
        docker compose logs -f backend
        ;;
    
    logs-frontend)
        echo "Showing frontend logs (Ctrl+C to exit)..."
        docker compose logs -f frontend
        ;;
    
    logs-db)
        echo "Showing database logs (Ctrl+C to exit)..."
        docker compose logs -f postgres
        ;;
    
    build)
        echo "Building Docker images..."
        docker compose build --no-cache
        ;;
    
    clean)
        echo "Cleaning up containers and volumes..."
        read -p "This will delete all data. Are you sure? (yes/no): " confirm
        if [ "$confirm" = "yes" ]; then
            docker compose down -v
            echo "✓ Cleaned up"
        else
            echo "Cancelled"
        fi
        ;;
    
    status)
        echo "Container Status:"
        docker compose ps
        ;;
    
    shell-backend)
        echo "Opening shell in backend container..."
        docker exec -it rustpass_backend /bin/bash
        ;;
    
    shell-db)
        echo "Opening PostgreSQL shell..."
        docker exec -it postgres psql -U postgres -d rustpass
        ;;
    
    backup-db)
        BACKUP_FILE="backup-$(date +%Y%m%d_%H%M%S).sql"
        echo "Backing up database to $BACKUP_FILE..."
        docker exec postgres pg_dump -U postgres rustpass > "$BACKUP_FILE"
        echo "Database backed up to $BACKUP_FILE"
        ;;
    
    restore-db)
        if [ -z "$2" ]; then
            echo "Usage: ./deploy.sh restore-db <backup-file.sql>"
            exit 1
        fi
        echo "Restoring database from $2..."
        cat "$2" | docker exec -i postgres psql -U postgres -d rustpass
        echo "Database restored"
        ;;
    
    help|--help|-h)
        show_help
        ;;
    
    *)
        echo "Unknown command: $1"
        echo "Run './deploy.sh help' for usage information"
        exit 1
        ;;
esac
