# PR assets: `[threads] harnesses`

Material for the upstream pull request from `feat/threads-capture-harnesses` (AGT-266).
It lives on this branch only, so that the pull request's changes stay free of it.

- `pr-description.md`: the draft description. Replace `#ISSUE` with the feature request's number.
  When you open the pull request, drag each screenshot onto its placeholder.
- `before.png` and `after.png`: `atuin threads import --harness claude-code` and
  `atuin threads list` with `harnesses = ["codex"]` and one Claude Code session on disk. The
  before image uses upstream `5772c29`, and the after image uses `b1260ce`.
- `capture-output.sh` and `render-screenshot.js`: how the screenshots were made.
  For example, `capture-output.sh target/debug/atuin after.txt` runs one build in a throwaway
  home, then `node render-screenshot.js after.txt "<title>" after.png` renders its output.
  The rendering needs Playwright.
