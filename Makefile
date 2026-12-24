# =============================================================================
# spec-artifacts-iso
# =============================================================================
# The semantic data models are defined once, in spec_artifacts_iso/semantic/
# main.tsp, and emitted to JSON Schema by the official TypeSpec emitter (that
# directory is its own npm project). The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned Quire CLI from npm.
# =============================================================================

CARGO ?= cargo
SEMANTIC_DIR = spec_artifacts_iso/semantic

.PHONY: help
help:
	@echo "make install        - npm ci in $(SEMANTIC_DIR): the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_artifacts_iso/schemas/ from $(SEMANTIC_DIR)/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - install the pinned Quire CLI and security provider module into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make verify-offline - schemas-check and test with networking disabled (NFR-001)"
	@echo "make bench          - time quire extract over the FR template (needs hyperfine)"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install semantic-install
install semantic-install:
	cd $(SEMANTIC_DIR) && npm ci --no-audit --no-fund

.PHONY: schemas
schemas:
	cd $(SEMANTIC_DIR) && npm run --silent generate

.PHONY: schemas-check
schemas-check:
	cd $(SEMANTIC_DIR) && npm run --silent check

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

# NFR-001 metric 2: run after `make install modules` and `cargo fetch --locked`;
# each measured command runs in its own network namespace.
.PHONY: verify-offline
verify-offline:
	./scripts/verify_offline.sh

.PHONY: bench
bench:
	./scripts/bench_quire_cli.sh

.PHONY: ci
ci: install modules lint test

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf $(SEMANTIC_DIR)/node_modules tools/node_modules target
