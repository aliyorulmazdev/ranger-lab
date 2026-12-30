# Contributing

Use a fork and a topic branch. Open a pull request against main. You do not need write access to the upstream repository.

**Route-only contributions:** follow [RRL](docs/RRL.md). Change one chain, condition or add-on hypothesis at a time. Include a source or reproducible observation, the patch, target zone ID and before/after results. The stable benchmark uses fixed seeds. Repeatedly tuning against those seeds can overfit: also provide independent in-game runs where possible. Do not optimize by changing the tests, HP or damage assumptions in the same route PR.

**Engine changes:** keep the replay and search on a single combat implementation, include a regression test, and document model changes. Keep private material, chat extracts, videos, game assets and local credentials out of Git.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --release --locked
cargo build --release --locked
python tools/service_check.py
npm --prefix web ci
npm --prefix web run build
```

For optional UI checks install Python Playwright and Chrome, start the release server, then run `python tools/browser_check.py`. Use `BROWSER_CHANNEL=chromium` for Playwright Chromium. The script creates test jobs only on loopback. Use a disposable local database. Screenshots go to the ignored .local directory.

CI uses read-only repository permissions and never deploys a pull request. Maintainers review route validity and test results before merging. A rebuild is required for contributions to affect the deployed service.
