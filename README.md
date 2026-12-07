# Rust_NTHASH_calc

Calculates the NT hash from a base64-encoded gMSA password blob for offline Golden gMSA attacks.

## Usage

```
./golden_gmsa_calc
Enter base64 blob: [BASE64_BLOB]
```

## Build

```
cargo build --release
```

## Static build (portable)

Download the precompiled binary for the static build, or build it yourself after you've cloned the repo

```
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

## License

MIT
