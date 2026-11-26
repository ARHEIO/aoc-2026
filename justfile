# List available commands
default:
    @just --list

# Run a day against its input.txt, e.g. `just run 3`
run day:
    cargo run --release -p day$(printf %02d {{day}})

# Run a day's tests, e.g. `just test 3`
test day:
    cargo test -p day$(printf %02d {{day}})

# Re-run a day's tests on every save (needs `cargo install bacon`)
watch day:
    bacon test -- -p day$(printf %02d {{day}})

# Run the shared aoc library's tests
test-lib:
    cargo test -p aoc

# Re-run the shared aoc library's tests on every save (needs `cargo install bacon`)
watch-lib:
    bacon test -- -p aoc

# Open the shared aoc library's docs in a browser
doc-lib:
    cargo doc -p aoc --no-deps --open

# Run every day's tests plus the shared library's
test-all:
    cargo test --workspace

# Format and lint everything
lint:
    cargo fmt --all
    cargo clippy --workspace --all-targets -- -D warnings
