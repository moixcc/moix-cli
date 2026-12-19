# cargo install --locked just
all:
    just --all

dev:
    cargo run --release

publish: test
    cargo publish

build: format
    cargo build --release

test: format
    cargo test --release

format:
    cargo fmt

tools:
    cargo install --locked \
        just
