# Build the project
build:
    cargo build --release

# Run the development server
run:
    cargo run

# Run with debug output
run-debug:
    RUST_LOG=debug cargo run

# Start server in background
background:
    cargo run &

# Clean build artifacts
clean:
    cargo clean

# Install dependencies first, then run
install-run:
    cargo build
    cargo run
