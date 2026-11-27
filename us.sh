# uncle:
cargo fmt --check
cargo check
cargo clippy --fix --allow-dirty --allow-staged -- -W clippy::pedantic -W clippy::nursery
