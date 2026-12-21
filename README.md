# pankosmia_web
A web server for Pankosmia applications

## Testing
This repo includes a test config file that will use a locally-compiled linux server and stub resources, including a non-React client.

To run all tests:
```
cargo test
```

To run integration tests:
```
cargo test --test integration

```

Tests that call a remote server (the `/api/gitea` endpoints, using `git.door43.org`) are marked `#[ignore]`, so they do not run with `cargo test`. To run them explicitly (network access required):
```
cargo test --test integration gitea -- --ignored
```

To run everything, including ignored tests:
```
cargo test -- --include-ignored
```

To run the server with a test setup:
```
cargo build # Makes debug build
# Run from top-level dir as test config uses relative paths
target/debug/pankosmia_web --help # CLI options
target/debug/pankosmia_web -c test_data/test_config.json
```
