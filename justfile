# https://just.systems

alias c := check
alias f := fmt
alias t := test

fmt *ARGS:
    cargo +nightly fmt {{ ARGS }}

check *ARGS:
    cargo clippy --workspace --all-targets --all-features -- {{ ARGS }}

doc *ARGS:
    cargo doc --workspace --no-deps {{ ARGS }}

test *ARGS:
    cargo nextest run --workspace --no-fail-fast --status-level=fail {{ ARGS }}
