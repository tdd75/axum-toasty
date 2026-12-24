# Load environment variables from .env file if it exists
ifneq (,$(wildcard ./.env))
    include .env
    export
endif

# Silence recipe command echo globally (same effect as prefixing every line with '@').
.SILENT:

MIGRATION_NAME_ARG := $(if $(name),--name $(name),)
BACKUP_KEY_ARG := $(if $(key),--key $(key),)
# Env file of the docker stack; .env sets ENV_FILE=.env.dev to run the same stack locally.
export STACK_NAME := $(or $(STACK_NAME),starter)
export ENV_FILE := $(or $(ENV_FILE),.env.prod)
PROD_COMPOSE := docker compose --env-file $(ENV_FILE) -f docker-compose.prod.yml

# Default target
.PHONY: all
all: setup docker-dev db-migrate db-seed

# ------------------------------------------------------------------------------
# Environment Setup
# ------------------------------------------------------------------------------

.PHONY: setup
setup:
	pre-commit install
	cargo install cargo-llvm-cov

# ------------------------------------------------------------------------------
# Running the Application
# ------------------------------------------------------------------------------

.PHONY: dev
dev:
	RUST_LOG=debug RUST_BACKTRACE=1 cargo run --bin axum-toasty

.PHONY: prod
prod:
	RUST_LOG=info RUST_BACKTRACE=1 APP_HOST=0.0.0.0 cargo run --release --bin axum-toasty

.PHONY: check
check:
	cargo check --workspace

# ------------------------------------------------------------------------------
# Testing
# ------------------------------------------------------------------------------

# Exclude entry points and infrastructure code from coverage:
# - main.rs, config/bin/: application entry points
# - core/async/: scheduler and worker infrastructure
# - messaging/, broadcast/: requires message broker infrastructure
COV_IGNORE := --ignore-filename-regex='(main\.rs|config/bin/|core/async/|messaging/|broadcast/)'

ifdef COV
COV_FLAG := --fail-under-lines $(COV)
endif

.PHONY: test
test:
	RUST_BACKTRACE=1 cargo test

# Same steps as GitHub CI, on a clean copy of HEAD without .env.
.PHONY: ci
ci:
	rm -rf target/ci-src && mkdir -p target/ci-src
	git archive HEAD | tar -x -C target/ci-src
	cd target/ci-src && env -i HOME="$(HOME)" PATH="$(PATH)" CARGO_TARGET_DIR="$(CURDIR)/target/ci" \
		sh -c 'cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test'

.PHONY: test-cov
test-cov:
	cargo llvm-cov --no-cfg-coverage --summary-only $(COV_FLAG) $(COV_IGNORE)

.PHONY: test-cov-report
test-cov-report:
	cargo llvm-cov --no-cfg-coverage --html --open $(COV_FLAG) $(COV_IGNORE)

# ------------------------------------------------------------------------------
# Formatting & Linting
# ------------------------------------------------------------------------------

.PHONY: lint
lint:
	cargo fmt --all -- --color always
	cargo clippy --all-targets -- -D warnings

# ------------------------------------------------------------------------------
# Git
# ------------------------------------------------------------------------------

.PHONY: commit-amend
commit-amend:
	./scripts/commit-amend.sh

# ------------------------------------------------------------------------------
# Database
# ------------------------------------------------------------------------------

.PHONY: db-wait
db-wait:
	./scripts/db-wait.sh

.PHONY: db-generate
db-generate: db-wait
	cargo run --bin toasty -- migration generate $(MIGRATION_NAME_ARG)

.PHONY: db-migrate
db-migrate: db-wait
	cargo run --bin toasty -- migration apply

.PHONY: db-reset
db-reset: db-wait
	cargo run --bin toasty -- migration reset

.PHONY: db-snapshot
db-snapshot:
	cargo run --bin toasty -- migration snapshot

.PHONY: db-seed
db-seed: db-wait
	cargo run --bin runbook -- run seed

.PHONY: db-backup
db-backup: db-wait
	cargo run --bin runbook -- run backup-db

.PHONY: db-backups
db-backups:
	cargo run --bin runbook -- run list-backups

.PHONY: db-restore
db-restore: db-wait
	cargo run --bin runbook -- run restore-db $(BACKUP_KEY_ARG)

# ------------------------------------------------------------------------------
# Docker
# ------------------------------------------------------------------------------

.PHONY: docker-dev
docker-dev:
	docker compose down
	docker compose up --build -d

.PHONY: docker-prod
docker-prod:
	docker network create "$(or $(STACK_NAME),starter)-web" 2>/dev/null || true
	$(PROD_COMPOSE) build
	$(PROD_COMPOSE) down
	$(PROD_COMPOSE) up -d postgres redis
	$(PROD_COMPOSE) run --rm --no-deps axum bash -c 'toasty migration apply && /app/runbook run seed'
	$(PROD_COMPOSE) up -d

# Zero-downtime release: build, migrate, then swap the app container once the new one is healthy.
.PHONY: deploy
deploy:
	docker network create "$(or $(STACK_NAME),starter)-web" 2>/dev/null || true
	$(PROD_COMPOSE) build axum
	$(PROD_COMPOSE) up -d --no-recreate postgres redis
	$(PROD_COMPOSE) run --rm --no-deps axum bash -c 'toasty migration apply && /app/runbook run seed'
	$(PROD_COMPOSE) up -d --no-deps nginx certbot
	$(PROD_COMPOSE) exec -T nginx sh -c '/docker-entrypoint.d/20-envsubst-on-templates.sh >/dev/null && nginx -t -q && nginx -s reload'
	scripts/rollout.sh axum backend 8000 --env-file $(ENV_FILE) -f docker-compose.prod.yml

# Releases main of this repo and the frontend (FE_DIR) to the prod server (PROD_HOST, in .env).
FE_DIR ?= ../my-sveltekit
PROD_URL ?=
.PHONY: release-prod
release-prod:
	test -n "$(PROD_URL)" || { echo "Set PROD_URL to the public site URL"; exit 1; }
	test -n "$(PROD_HOST)" || { echo "Set PROD_HOST (user@host of the prod server) in .env"; exit 1; }
	scripts/release-prod.sh $(PROD_HOST) $(FE_DIR) $(PROD_URL)

.PHONY: prod-db-backup
prod-db-backup:
	$(PROD_COMPOSE) exec -T axum /app/runbook run backup-db

.PHONY: prod-db-backups
prod-db-backups:
	$(PROD_COMPOSE) exec -T axum /app/runbook run list-backups

.PHONY: prod-db-restore
prod-db-restore:
	$(PROD_COMPOSE) exec -T axum /app/runbook run restore-db $(BACKUP_KEY_ARG)

# ------------------------------------------------------------------------------
# Benchmarking
# ------------------------------------------------------------------------------

.PHONY: benchmark
benchmark:
	k6 run benchmark/index.js
