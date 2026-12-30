.PHONY: test build dfir-audit
test:
	docker run --rm --memory=30g --memory-swap=48g --cpus=8 -u "$$(id -u):$$(id -g)" -v "$${HOME}/.cargo/registry:/usr/local/cargo/registry" -v "$${PWD}:/app" -w /app rust:1.85-alpine cargo test
build:
	docker run --rm --memory=30g --memory-swap=48g --cpus=8 -u "$$(id -u):$$(id -g)" -v "$${HOME}/.cargo/registry:/usr/local/cargo/registry" -v "$${PWD}:/app" -w /app rust:1.85-alpine cargo build --release
dfir-audit:
	docker run --rm --memory=30g --memory-swap=48g --cpus=8 -u "$$(id -u):$$(id -g)" -v "$${HOME}/.cargo/registry:/usr/local/cargo/registry" -v "$${PWD}:/app" -w /app rust:1.85-alpine cargo run --quiet -- dfir-verify
