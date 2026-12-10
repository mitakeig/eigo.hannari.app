# Run from the repo root in Git Bash (GNU make: `scoop install make`).
SHELL := bash
COMPOSE_DEV := docker compose -f deploy/compose.dev.yml

.PHONY: help install env db-up db-down db-reset migrate dev test lint fmt build

help: ## List targets
	@grep -E '^[a-z-]+:.*##' $(MAKEFILE_LIST) | sed 's/:.*## /\t/'

install: ## npm ci
	npm ci

env: ## Create .env from .env.example and generate APP_KEY (first run only)
	@test -f .env || cp .env.example .env
	@grep -q '^APP_KEY=.\+' .env || laravel key:generate

db-up: ## Start local PostgreSQL and wait until healthy
	$(COMPOSE_DEV) up -d --wait

db-down: ## Stop local PostgreSQL (data kept)
	$(COMPOSE_DEV) down

db-reset: ## Wipe local DB data
	$(COMPOSE_DEV) down -v

migrate: ## Run migrations
	laravel migrate

dev: ## Server + queue worker + Vite on http://127.0.0.1:8000
	laravel dev

test: ## Rust tests + frontend checks
	cargo test
	npm run check
	npm run types:check

lint: ## fmt check + clippy
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

fmt: ## Format Rust and frontend
	cargo fmt
	npm run check:fix

build: ## Production build (frontend + release binary)
	npm run build
	cargo build --release
