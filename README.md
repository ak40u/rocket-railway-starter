# Rocket starter for Railway

A Rocket 0.5 JSON API on current Rust, in an 18 MB container.

## Why this exists

The Rocket template on Railway builds from a repository last touched in May 2023,
and none of its deployments come up. The reason is one line in its `Cargo.toml`:

```toml
rocket = "0.5.0-rc.1"
```

That is a release candidate published in 2022. Rocket 0.5.0 shipped as a final
release in November 2023 and is now at 0.5.1 — but the pin holds the project on
the prerelease, whose dependency tree no longer resolves against current crates.

This starter pins `rocket = "0.5.1"` and commits `Cargo.lock`, so the build is
reproducible rather than dependent on what crates.io looked like that morning.

## What's in here

| File | Why it exists |
|------|---------------|
| `src/main.rs` | Three routes and the JSON types they return |
| `Rocket.toml` | Binds `0.0.0.0` — the default `127.0.0.1` is unreachable from outside a container |
| `Dockerfile` | Two stages: build with the Rust toolchain, ship the static binary on Alpine |
| `Cargo.lock` | Committed, so the dependency tree is fixed |
| `railway.json` | Health check on `/health`, restart on failure |

Three details worth keeping if you rewrite this:

- **Dependencies are built before the sources are copied.** The build stage
  compiles a placeholder `main.rs` first, so editing real code reuses that cached
  layer instead of rebuilding all 162 crates. Rust rewards this more than most
  languages.
- **`ROCKET_PORT` is set from `PORT` in the entrypoint.** Rocket reads its own
  environment variable; the platform provides a different one.
- **`lto = true` and `strip = true`.** The release profile trades build time for a
  smaller binary — the whole runtime image is 18 MB, which is most of why a
  redeploy is quick.

## Endpoints

| Method | Path | Does |
|--------|------|------|
| GET | `/` | Lists the endpoints |
| GET | `/health` | `{"status":"ok"}` |
| GET | `/greet?name=world` | Greets, 400 with a readable body when `name` is missing |

## Run locally

```bash
cargo run
```

Or the way it is deployed:

```bash
docker build -t rocket-starter .
docker run -p 8080:8080 -e PORT=8080 rocket-starter
```

## Configuration

| Variable | Required | Purpose |
|----------|----------|---------|
| `PORT` | no | Defaults to 8080; mapped to `ROCKET_PORT` |

Any other Rocket setting can be supplied the same way, as `ROCKET_*` environment
variables, or added to `Rocket.toml`.

## License

MIT
