# pankosmia_web
A web server for Pankosmia applications

## Testing
This repo includes a test config file that will use a locally-compiled linux server and stub resources, including a non-React client.

```
cargo build # Makes debug build
# Run from top-level dir as test config uses relative paths
target/debug/pankosmia_web --help # CLI options
target/debug/pankosmia_web -c test_data/test_config.json
```
