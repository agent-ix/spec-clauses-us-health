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
	@echo "make test-package   - run the profiles and the matrix with PACKAGE_CONSUMER, QUOIN and QUIRE"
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

# The person who releases the module runs this before the tag, with the current
# release or main of the three programs. The package consumer is not public, so
# `make test` and CI do not run it.
.PHONY: test-package
test-package:
	@test -n "$(PACKAGE_CONSUMER)" || { echo "test-package needs PACKAGE_CONSUMER: the path of the program that reads the submission profiles" >&2; exit 2; }
	@test -n "$(QUOIN)" || { echo "test-package needs QUOIN: the path of the quoin binary" >&2; exit 2; }
	@test "$(origin QUIRE)" != file || { echo "test-package needs QUIRE: the path of the quire binary" >&2; exit 2; }
	$(PACKAGE_CONSUMER) --version
	$(QUOIN) --version
	$(QUIRE) --version
	PACKAGE_CONSUMER="$(abspath $(PACKAGE_CONSUMER))" QUOIN="$(abspath $(QUOIN))" QUIRE="$(abspath $(QUIRE))" \
		$(CARGO) test --locked $(CARGO_TEST_FLAGS) --features package-consumer \
		--test discharge --test hipaa_package --test trace_matrix --test documentation_level --test readme_example --test consumer_commands -- $(TEST_FLAGS)

.PHONY: publish-check
publish-check:
	$(QUIRE) publish-check --module spec_clauses_us_health

.PHONY: lint
lint:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets --all-features -- -D warnings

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
