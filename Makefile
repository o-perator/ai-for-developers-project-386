.PHONY: up start down build test lint check generate

up start:
	docker compose up --build

down:
	docker compose down

build:
	docker compose build backend frontend api

test: build
	docker compose run --no-deps --rm backend cargo test
	docker compose run --no-deps --rm frontend npm run test

lint: build
	docker compose run --no-deps --rm backend cargo fmt --check
	docker compose run --no-deps --rm backend cargo clippy --all-targets -- -D warnings
	docker compose run --no-deps --rm frontend npm run lint
	docker compose run --no-deps --rm frontend npm run check
	docker compose run --no-deps --user "$$(id -u):$$(id -g)" --rm api npm run lint

check: test lint

generate: build
	docker compose run --no-deps --user "$$(id -u):$$(id -g)" --rm api npm run compile
	docker run --rm --user "$$(id -u):$$(id -g)" -v "$(CURDIR):/local" openapitools/openapi-generator-cli:v7.18.0 generate \
		-i /local/api/openapi/openapi.yaml \
		-g typescript-fetch \
		-o /local/frontend/src/lib/api/generated \
		--additional-properties=npmName=calendar-api,supportsES6=true
