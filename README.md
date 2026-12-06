# Calendar Version Build Helper
`calver-build` is a build-script helper that emits a version for the crate
being build.

## Format
The version is in the format `YYYY.MM.N (build: #####)`
- `YYYY.MM` comes from the HEAD commit's date (UTC), so a given commit always
produces the same version no matter  when it is built.
- `N` is the number of commits since the start of that month.
- `#####` is the total commit count (`git rev-list --count HEAD`).

## Usage
Add this to each project's `Cargo.toml`:

```toml
[build-dependencies]
calver-build = { git = "https://github.com/zanshin/calver-build" }
```

Add a `build.rs` next to `Cargo.toml`

```rust
fn main() { calver_build::emit(); }
```
```

Then in the crate's code:

```rust
println!("{}", env!("APP_VERSION_FULL")); // 2026.12.18 (build 01234)
```

## Compile-time environment variables

- `APP_VERSION`      - `2026.12.18`
- `APP_BUILD`        - `01234`
- `APP_VERSION_FULL` - `2026.12.18 (build 01234)`
- `APP_COMMIT`       - short hash, e.g. `a3f9c21`

Outside of a git repository, all of them are set to `unknown`.
