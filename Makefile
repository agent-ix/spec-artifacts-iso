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

FCD_REV := ced6fc616ac2394c6494105d583f9f4e2d4e3c92
FCD_REPOSITORY ?= https://github.com/agent-ix/filament-core-data.git
FCD_DIR := tools/native
NATIVE_BIN := tools/native-bin
MODULE_PACKAGE := $(NATIVE_BIN)/bin/module-package

.PHONY: help
help:
	@echo "make install        - npm ci in $(SEMANTIC_DIR): the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_artifacts_iso/schemas/ from $(SEMANTIC_DIR)/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - install the pinned Quire CLI and security provider module into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make native-setup   - build the packing tool from filament-core-data at FCD_REV and install its tools"
	@echo "make native-lower   - check the native declarations and their samples"
	@echo "make verify-offline - schemas-check and test with networking disabled (NFR-001)"
	@echo "make bench          - time quire extract over the FR skeleton (needs hyperfine)"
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

.PHONY: native-compiler
native-compiler:
	test -d $(FCD_DIR)/.git || git init --quiet $(FCD_DIR)
	git -C $(FCD_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(FCD_REV)
	git -C $(FCD_DIR) checkout --quiet --detach $(FCD_REV)
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=target $(CARGO) install --locked \
		--path crates/semantic-compiler --root $(CURDIR)/$(NATIVE_BIN)

.PHONY: native-setup
native-setup: install native-compiler
	cd $(FCD_DIR) && pnpm install --frozen-lockfile
	cd $(FCD_DIR) && poetry env use python3.13 && poetry install
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false $(CARGO) fetch --locked --manifest-path crates/module-dataclass/Cargo.toml

.PHONY: native-lower
native-lower: install native-compiler
	$(MODULE_PACKAGE) check --repository . --module spec_artifacts_iso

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
	rm -rf $(SEMANTIC_DIR)/node_modules tools/node_modules target $(FCD_DIR) $(NATIVE_BIN)
