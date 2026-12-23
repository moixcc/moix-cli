# cargo install --locked just
all:
    just --all

dev:
    cargo run --release

publish: format test
    cargo publish

build: test
    cargo build --release

bloat:
    cargo bloat --release --crates

test:
    cargo test --release

format:
    cargo fmt

# sudo apt install -y upx
upx:
    upx --best ./target/release/moix

tools:
    cargo install --locked \
        just cargo-bloat

# MOIX
install:
    cargo install --path .

# EXAMPLE
example:
    moix new ./example

dev-example: build-example
    cd ./example && moix dev

build-example:
    cd ./example && moix build
