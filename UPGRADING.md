# Upgrading

Upgrades break working code that nobody touched, so each one gets its own commit.

1. **One thing at a time.** One framework release, one Rust version or one group of related packages. Never together with a feature or a fix.
2. **Read the release notes first.** Look for breaking changes and changed defaults, above all in sign-in, sessions, the database and queues.
3. **Run `scripts/check.sh`**, then walk through the changed pages in a browser.
4. **Say in the commit message** what changed, from which version to which.
5. **If a check fails, the upgrade waits.** Never loosen a check to let one through.

| What | Where it is pinned | Notes |
| --- | --- | --- |
| Laravel for Rust | `Cargo.toml`, exact version | Go one release at a time, with the `upgrading-laravel-rust` skill. |
| Rust | `rust-toolchain.toml` | New versions add lints. Fix the code. |
| Rust packages | `Cargo.lock` | `cargo update -p <package>`. A new licence needs a decision before it goes into `deny.toml`. |
| Front-end packages | `package-lock.json` | `npm outdated` shows what is behind. |
| GitHub Actions | `.github/workflows/`, by commit | Dependabot suggests updates each week. |
| PostgreSQL | `.github/workflows/ci.yml` | Run the whole suite on the new version first. |
