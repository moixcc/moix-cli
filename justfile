# cargo install --locked just
all:
    just --all

dev *ARGS:
    cargo run --release -- {{ ARGS }}

publish: format test
    cargo publish

build: test
    cargo build --release

bloat:
    cargo bloat -n 3 --release --crates

test:
    cargo test --release --doc

doc:
    cargo doc --release --open

format:
    cargo fmt

# sudo apt install -y upx
upx:
    upx --best ./target/release/moix

tools:
    cargo install --locked \
        just cargo-bloat

# MOIX LOCAL
install:
    cargo install --path .
