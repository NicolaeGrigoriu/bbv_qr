DC := docker compose

.PHONY: bootstrap up down logs shell migrate psql prod-up prod-down

bootstrap: ## Build dev image and scaffold the app (once)
	./docker/bootstrap.sh
up: ## Start dev stack
	$(DC) up
down:
	$(DC) down
logs:
	$(DC) logs -f
shell: ## Shell in the Rust/Node dev container
	$(DC) exec app bash
migrate:
	$(DC) exec app laravel migrate
psql:
	$(DC) exec pgsql psql -U bbv bbv_qr
prod-up:
	$(DC) --env-file .env.production -f compose.prod.yaml up -d --build
prod-down:
	$(DC) --env-file .env.production -f compose.prod.yaml down
