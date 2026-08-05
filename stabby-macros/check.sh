echo "old solver"
cargo clean --workspace -p stabby-macros
# cargo clean
cargo +nightly check
echo "new solver"
cargo clean --workspace -p stabby-macros
# cargo clean
RUSTFLAGS="-Znext-solver=globally" cargo +nightly check
