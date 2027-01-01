
COMMIT = $(shell git rev-parse --short HEAD)
DOCKER_EXTRA ?=
DOCKER_BUILDKIT=1
BUMP ?= fix



.PHONY: lib/test
lib/test:
	cargo  test --manifest-path Cargo.toml

.PHONY: pprofrs/test
pprofrs/test:
	cargo  test --manifest-path Cargo.toml --features backend-pprof-rs

.PHONY: mimalloc/test
mimalloc/test:
	cargo  test --manifest-path Cargo.toml --features backend-mimalloc -- --test-threads 1

.PHONY: mimalloc/test/server
mimalloc/test/server:
	go -C e2e test -count=1 -v -timeout=25m -skip '^TestProfileTimestamps$$' ./...

.PHONY: timestamps/test/server
timestamps/test/server:
	go -C e2e test -count=1 -v -timeout=10m -run '^TestProfileTimestamps$$' ./...

.PHONY: test
test: pprofrs/test mimalloc/test lib/test


.PHONY: rust/fmt
rust/fmt:
	cargo fmt --all


.PHONY: rust/fmt/check
rust/fmt/check:
	cargo fmt --all --check

.PHONY: rust/cross-compile/arm
rust/cross-compile/arm:
	docker build -t pyroscope-arm-cross -f ci/Dockerfile.arm-cross ci
	docker run --rm -v $(shell pwd):/work pyroscope-arm-cross cargo build --locked --target arm-unknown-linux-gnueabi --all-features
