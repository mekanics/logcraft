.PHONY: check format lint typecheck test schemas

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
