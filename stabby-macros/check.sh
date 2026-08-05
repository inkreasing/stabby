echo "old solver"
cargo clean --workspace -p stabby-macros
# cargo clean
perf stat -e instructions cargo +nightly check
echo "new solver"
cargo clean --workspace -p stabby-macros
# cargo clean
RUSTFLAGS="-Znext-solver=globally" perf stat -e instructions cargo +nightly check
