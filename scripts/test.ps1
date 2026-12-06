# Runs the test suite in a Linux container. Database tests can't run natively on Windows with
# laravel-rust 0.2: sqlx can't rebuild SQLite URLs for Windows paths. Requires Docker Desktop.
#
#   ./scripts/test.ps1              # all tests
#   ./scripts/test.ps1 devices      # tests whose names match "devices"

$root = Split-Path -Parent $PSScriptRoot

docker run --rm `
    -v "${root}:/app" `
    -v testauth-target:/target `
    -v testauth-cargo:/usr/local/cargo/registry `
    -w /app `
    -e CARGO_TARGET_DIR=/target `
    -e CARGO_BUILD_BUILD_DIR=/target `
    rust:latest cargo test @args

exit $LASTEXITCODE
