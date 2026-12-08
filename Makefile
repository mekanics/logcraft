.PHONY: check format lint typecheck test schemas docs-reference

check:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

format:
	cargo fmt

lint:
	cargo clippy --all-targets -- -D warnings

typecheck:
	cargo check --all-targets

test:
	cargo test

schemas:
	LOGCRAFT_BLESS_SCHEMAS=1 cargo test schema::
	$(MAKE) docs-reference

docs-reference:
	LOGCRAFT_BLESS_DOCS=1 cargo test --test website_reference
