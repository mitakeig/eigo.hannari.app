# Run from sys/ in Git Bash (GNU make: `scoop install make`).
SHELL := bash
LARAVEL_DIR := laravel
COMPOSE_DEV := docker compose -f deploy/compose.dev.yml
# Commands for the Laravel app run inside laravel/
IN_APP := cd $(LARAVEL_DIR) &&

.PHONY: help install env db-up db-down db-reset up down logs sh migrate dev test lint fmt build image image-run

help: ## List targets
	@grep -E '^[a-z-]+:.*##' $(MAKEFILE_LIST) | sed 's/:.*## /\t/'

install: ## npm ci
	$(IN_APP) npm ci

env: ## Create .env from .env.example and generate APP_KEY (first run only)
	@$(IN_APP) test -f .env || cp .env.example .env
	@$(IN_APP) grep -q '^APP_KEY=.\+' .env || laravel key:generate

db-up: ## Start local PostgreSQL and wait until healthy
	$(COMPOSE_DEV) up -d --wait

db-down: ## Stop local PostgreSQL (data kept)
	$(COMPOSE_DEV) stop postgres

db-reset: ## Wipe all dev containers and volumes (DB data, node_modules, target)
	$(COMPOSE_DEV) --profile full down -v

up: ## Everything in containers: PostgreSQL + app (http://localhost:8000, Vite on :5173)
	$(COMPOSE_DEV) --profile full up -d --build

down: ## Stop all dev containers (data kept)
	$(COMPOSE_DEV) --profile full down

logs: ## Follow app container logs
	$(COMPOSE_DEV) logs -f app

sh: ## Shell in the app container
	$(COMPOSE_DEV) exec app bash

migrate: ## Run migrations
	$(IN_APP) laravel migrate

dev: ## Server + queue worker + Vite on http://127.0.0.1:8000
	$(IN_APP) laravel dev

test: ## Rust tests + frontend checks
	$(IN_APP) cargo test
	$(IN_APP) npm run check
	$(IN_APP) npm run types:check

lint: ## fmt check + clippy
	$(IN_APP) cargo fmt --check
	$(IN_APP) cargo clippy --all-targets -- -D warnings

fmt: ## Format Rust and frontend
	$(IN_APP) cargo fmt
	$(IN_APP) npm run check:fix

build: ## Production build (frontend + release binary)
	$(IN_APP) npm run build
	$(IN_APP) cargo build --release

# Run from sys/. The tag is the git commit (the production tag must be the 40-char sha).
IMAGE_TAG ?= local

image: ## Build the production image eigo:$(IMAGE_TAG) (linux/amd64)
	docker build --platform linux/amd64 -f deploy/Dockerfile -t eigo:$(IMAGE_TAG) laravel

image-run: ## Smoke-test the production image against the local PostgreSQL (http://localhost:8080)
	@docker run --rm -p 127.0.0.1:8080:8000 --read-only --tmpfs /tmp --tmpfs /app/storage:uid=10001,gid=10001 	  -e APP_URL=http://localhost:8080 -e APP_KEY=$$(docker run --rm eigo:$(IMAGE_TAG) key:generate --show) 	  -e DATABASE_URL=postgres://postgres:postgres@host.docker.internal:5432/eigo 	  eigo:$(IMAGE_TAG)
