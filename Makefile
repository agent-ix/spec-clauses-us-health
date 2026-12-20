# =============================================================================
# spec-clauses-us-health
# =============================================================================
# The module is data: clause-set JSON under spec_clauses_us_health/clauses/
# listed by spec_clauses_us_health/manifest.yaml. The tests are Rust:
# `cargo test` runs the pinned Quire CLI over the clause sets, the
# specification and the synthetic corpus. Node is used only to install the
# pinned Quire CLI and modules from npm and to stage the npm package.
# =============================================================================

CARGO ?= cargo
QUIRE ?= tools/node_modules/.bin/quire

.PHONY: help
help:
	@echo "make install        - npm ci: the root project (it has no dependencies)"
	@echo "make modules        - install the pinned Quire CLI and modules into tools/"
	@echo "make test           - cargo test: Quire evaluates and checks the clause sets"
	@echo "make publish-check  - quire publish-check: refuse restricted clause text"
	@echo "make lint           - cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install
install:
	npm ci --no-audit --no-fund

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: publish-check
publish-check:
	$(QUIRE) publish-check --module spec_clauses_us_health

.PHONY: lint
lint:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

.PHONY: ci
ci: install modules lint test publish-check

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules tools/node_modules target
