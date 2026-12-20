#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Format the crate in the ephemeral CI checkout before compiling. A committed rustfmt check
# will be enabled once the initial adapter has been compiled against the repository WIT.
cargo fmt
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
python3 -m json.tool plugin.json >/dev/null
