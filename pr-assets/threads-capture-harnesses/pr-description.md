Closes #ISSUE

Adds `harnesses` under `[threads]`, a list of the agents whose threads are captured and imported, by the names `--harness` takes:

```toml
[threads]
enabled = true
harnesses = ["claude-code", "codex"]
```

Without the list, every agent is captured as before. An empty list captures none.

My use case is a work laptop: I want Claude Code and Codex threads synced, but Copilot's sessions there belong to my employer, so they shouldn't reach my sync account.

What changes:

- The list is part of the daemon's capture policy. The engine starts listeners only for the listed agents, and an import skips the rest.
- `atuin threads import --harness <agent>` and `atuin threads push` fail for an agent that the list leaves out, with a message naming the setting. This matches how `push` already fails when capture is off.
- A name atuin doesn't know is logged as a warning and ignored, so a config shared with a newer atuin still loads.
- Like `capture_tools` and the capture filters, the list applies after the daemon restarts. A live reload would mean changing how `set_capture` follows the config, which I left out to keep this small. I'm happy to add it if you'd rather have it.
- Threads already captured are kept, and threads synced from other machines still arrive.

Docs are in `docs/docs/ai/threads.md` and the default `config.toml`. Tests cover parsing the list, the policy check, and an e2e case in `e2e_ai_sessions.rs` where a daemon with `harnesses = ["codex"]` captures a Codex transcript but not a Claude Code one, even after `atuin threads import`.

Screenshots, with `harnesses = ["codex"]` and one Claude Code session on disk. Before, the Claude Code session is captured anyway. After, the import is refused and nothing is captured.

BEFORE_SCREENSHOT

AFTER_SCREENSHOT

## Checks
- [ ] I am happy for maintainers to push small adjustments to this PR, to speed up the review cycle
- [ ] I have checked that there are no existing pull requests for the same thing

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01Mv1UtVYjKC6dRuL9sCVqrA

<!-- atuin-pr-template-necessary-for-ci: v2 -->
