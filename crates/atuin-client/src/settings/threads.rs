//! `[threads]`: capturing coding agents' threads, and the `atuin threads resume` picker.
//!
//! Before `[threads]`, these were `ai.capture_sessions`, `ai.capture_tools` and `[ai.sessions]`,
//! which are still read for any it doesn't set (see `Settings::with_legacy_keys`).
//!
//! Only the picker-specific knobs live here. The look and feel (`style`, `invert`, `show_preview`,
//! `max_preview_height`, `enter_accept`, `keymap_mode`, `theme`) is read from the top-level
//! settings, so the picker matches the history search without configuring it twice.

#[cfg(feature = "ai")]
use atuin_common::harnesstools::AnyHarness;
use clap::ValueEnum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[cfg(feature = "ai")]
use crate::ai_session::HarnessKind;

/// Which threads the picker shows, cycled with ctrl-r in this order (see [`Self::CYCLE`]).
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, ValueEnum, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum AiSessionFilterMode {
    /// Every thread, from every host.
    Global,
    /// Threads recorded on this host.
    Host,
    /// Threads whose working directory is inside the current git repository.
    Workspace,
    /// Threads started in the current directory.
    Directory,
    /// Threads on the current git branch of the current repository.
    Branch,
}

impl AiSessionFilterMode {
    /// The order ctrl-r cycles through the modes, wrapping around: from every thread (where the
    /// picker opens) narrowing to the workspace, its branch and the directory, then this host's.
    /// The picker lists them in this order.
    pub const CYCLE: [Self; 5] =
        [Self::Global, Self::Workspace, Self::Branch, Self::Directory, Self::Host];

    /// The mode's name in upper case, as the ultracompact picker abbreviates it.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Global => "GLOBAL",
            Self::Host => "HOST",
            Self::Workspace => "WORKSPACE",
            Self::Directory => "DIRECTORY",
            Self::Branch => "BRANCH",
        }
    }
}

/// Per-harness resume command templates. Unset harnesses use the built-in command.
///
/// A template replaces the harness's program and arguments; the harness still decides whether a
/// thread can be resumed and from which directory (the command runs after `cd -- <cwd> &&`). It
/// is split into words like a shell command line, then these placeholders are substituted inside
/// their word (so never quote them):
/// - `{id}`: the harness's native session id;
/// - `{path}`: the thread's native transcript (or database) on this machine;
/// - `{cwd}`: the thread's working directory.
///
/// The substituted value stays one argument of the harness command, but it is not quoted for a
/// shell, so never hand a placeholder to another shell (`sh -c "cd {cwd} && …"`): that shell
/// would split and expand it.
///
/// For example: `claude = "claude --resume {id} --permission-mode plan"`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct AiSessionResume {
    /// The command that resumes a Claude Code thread.
    #[serde(alias = "claude-code", alias = "claude_code")]
    pub claude: Option<String>,
    /// The command that resumes a Codex thread.
    pub codex: Option<String>,
    /// The command that resumes a Grok thread.
    #[serde(alias = "grok-build", alias = "grok_build")]
    pub grok: Option<String>,
    /// The command that resumes an opencode thread.
    pub opencode: Option<String>,
    /// The command that resumes a pi thread.
    pub pi: Option<String>,
    /// The command that resumes an omp thread.
    pub omp: Option<String>,
    /// The command that resumes a GitHub Copilot thread.
    pub copilot: Option<String>,
    /// The command that resumes an Amp thread.
    pub amp: Option<String>,
    /// The command that resumes a Kiro thread.
    pub kiro: Option<String>,
    /// The command that resumes a Hermes thread.
    pub hermes: Option<String>,
    pub vibe: Option<String>,
    pub antigravity: Option<String>,
}

impl AiSessionResume {
    /// The configured template for `harness`, if any.
    #[cfg(feature = "ai")]
    #[must_use]
    pub fn template(&self, harness: HarnessKind) -> Option<&str> {
        match harness {
            HarnessKind::ClaudeCode => self.claude.as_deref(),
            HarnessKind::Codex => self.codex.as_deref(),
            HarnessKind::Grok => self.grok.as_deref(),
            HarnessKind::Opencode => self.opencode.as_deref(),
            HarnessKind::Pi => self.pi.as_deref(),
            HarnessKind::Omp => self.omp.as_deref(),
            HarnessKind::Copilot => self.copilot.as_deref(),
            HarnessKind::Amp => self.amp.as_deref(),
            HarnessKind::Kiro => self.kiro.as_deref(),
            HarnessKind::Hermes => self.hermes.as_deref(),
            HarnessKind::Vibe => self.vibe.as_deref(),
            HarnessKind::Antigravity => self.antigravity.as_deref(),
            HarnessKind::Unknown => None,
        }
    }
}

/// `[threads]`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct Threads {
    /// Whether the daemon captures live coding-agent threads (Claude Code, Codex, ...) into the
    /// synced record store. Off by default: capture copies the conversation (what was said, and
    /// the tools called, see [`Self::capture_tools`]) into the encrypted store used by sync, so
    /// it is strictly opt-in. `atuin setup --only --threads --daemon` turns it on, with the
    /// daemon it needs.
    pub enabled: bool,

    /// With [`Self::enabled`], also capture what each tool call was given and what it returned
    /// (commands and their output, files read and written), so a resumed thread has them too. On
    /// by default, with secrets redacted and each payload held to 64 KiB; off keeps only each
    /// tool's name.
    pub capture_tools: bool,

    /// The agents whose threads are captured and imported, by the names `--harness` takes
    /// (`claude-code`, `codex`, `copilot`, ...). Unset: every agent. An empty list captures
    /// none. A name that no agent has is ignored, so a config shared with an older atuin still
    /// loads there. Threads already captured are kept.
    pub harnesses: Option<Vec<String>>,

    /// The filter the picker opens in. Unset: `global`. A mode that can't apply here opens in
    /// `workspace` inside a git repository (`branch` on a detached `HEAD`), else in `global`; and
    /// `workspace` opens in `global` when the workspace has no threads at all.
    pub filter_mode: Option<AiSessionFilterMode>,

    /// Height of the inline picker. Unset: the top-level `inline_height`.
    pub inline_height: Option<u16>,

    /// Ask where to resume a thread once it's chosen (enter or tab): in its own harness, or
    /// continued in another one installed here. When false, a thread resumes in its own harness
    /// straight away; the chooser still opens for one that can't.
    pub resume_chooser: bool,

    /// Take the mouse: the wheel scrolls the preview under it, or moves the selection over the
    /// list. While the picker has the mouse, most terminals still select text with shift held
    /// while dragging (option in iTerm2, fn in macOS Terminal). Unset: as the top-level
    /// `no_mouse` says (on, by default).
    pub mouse: Option<bool>,

    /// Per-harness resume command templates.
    pub resume: AiSessionResume,
}

impl Default for Threads {
    fn default() -> Self {
        Self {
            enabled: false,
            capture_tools: true,
            harnesses: None,
            filter_mode: None,
            inline_height: None,
            resume_chooser: true,
            mouse: None,
            resume: AiSessionResume::default(),
        }
    }
}

/// The agents whose threads are captured and imported, as [`Threads::harnesses`] lists them.
#[cfg(feature = "ai")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CapturedHarnesses {
    /// Every agent: `harnesses` is unset.
    #[default]
    All,
    /// Only these agents.
    Only(Vec<HarnessKind>),
}

#[cfg(feature = "ai")]
impl CapturedHarnesses {
    /// Whether threads of `harness` are captured and imported.
    #[must_use]
    pub fn contains(&self, harness: HarnessKind) -> bool {
        match self {
            Self::All => true,
            Self::Only(harnesses) => harnesses.contains(&harness),
        }
    }
}

#[cfg(feature = "ai")]
impl Threads {
    /// The agents [`Self::harnesses`] lists, and the names in it that no agent has.
    #[must_use]
    pub fn captured_harnesses(&self) -> (CapturedHarnesses, Vec<&str>) {
        let Some(names) = &self.harnesses else {
            return (CapturedHarnesses::All, Vec::new());
        };
        let mut harnesses = Vec::new();
        let mut unknown = Vec::new();
        for name in names {
            match AnyHarness::from_name(name) {
                Ok(harness) => harnesses.push(HarnessKind::from(&harness)),
                Err(_) => unknown.push(name.as_str()),
            }
        }
        (CapturedHarnesses::Only(harnesses), unknown)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    fn empty_table_uses_defaults() {
        let parsed: Threads = toml::from_str("").unwrap();
        assert_eq!(parsed, Threads::default());
    }

    #[rstest]
    fn parses_every_field() {
        let parsed: Threads = toml::from_str(
            r#"
            enabled = true
            capture_tools = false
            harnesses = ["claude-code", "codex"]
            filter_mode = "global"
            inline_height = 20
            resume_chooser = false
            mouse = false

            [resume]
            claude = "claude --resume {id} --permission-mode plan"
            pi = "pi --session {id}"
            "#,
        )
        .unwrap();
        assert!(parsed.enabled);
        assert!(!parsed.capture_tools);
        assert_eq!(
            parsed.harnesses.as_deref(),
            Some(["claude-code".to_owned(), "codex".to_owned()].as_slice())
        );
        assert_eq!(parsed.filter_mode, Some(AiSessionFilterMode::Global));
        assert_eq!(parsed.inline_height, Some(20));
        assert!(!parsed.resume_chooser);
        assert_eq!(parsed.mouse, Some(false));
        #[cfg(feature = "ai")]
        {
            assert_eq!(
                parsed.resume.template(HarnessKind::ClaudeCode),
                Some("claude --resume {id} --permission-mode plan")
            );
            assert_eq!(parsed.resume.template(HarnessKind::Codex), None);
            assert_eq!(parsed.resume.template(HarnessKind::Pi), Some("pi --session {id}"));
        }
    }

    #[cfg(feature = "ai")]
    #[rstest]
    #[case::unset(None, CapturedHarnesses::All, &[])]
    #[case::empty(Some(&[][..]), CapturedHarnesses::Only(vec![]), &[])]
    #[case::names_and_aliases(
        Some(&["claude", "codex", "omp", "agy"][..]),
        CapturedHarnesses::Only(vec![
            HarnessKind::ClaudeCode,
            HarnessKind::Codex,
            HarnessKind::Omp,
            HarnessKind::Antigravity,
        ]),
        &[],
    )]
    #[case::unknown_ignored(
        Some(&["codex", "not-an-agent"][..]),
        CapturedHarnesses::Only(vec![HarnessKind::Codex]),
        &["not-an-agent"],
    )]
    fn captured_harnesses(
        #[case] names: Option<&[&str]>,
        #[case] expected: CapturedHarnesses,
        #[case] unknown: &[&str],
    ) {
        let threads = Threads {
            harnesses: names.map(|names| names.iter().map(|&name| name.to_owned()).collect()),
            ..Threads::default()
        };
        assert_eq!(threads.captured_harnesses(), (expected, unknown.to_vec()));
    }

    /// Every agent's own name, as `--harness` takes it, selects that agent alone.
    #[cfg(feature = "ai")]
    #[rstest]
    fn every_harness_name_selects_its_harness() {
        use atuin_common::harnesstools::Harness as _;

        for harness in AnyHarness::all() {
            let threads = Threads {
                harnesses: Some(vec![harness.name().to_owned()]),
                ..Threads::default()
            };
            let (captured, unknown) = threads.captured_harnesses();
            assert!(unknown.is_empty(), "{}", harness.name());
            assert_eq!(captured, CapturedHarnesses::Only(vec![HarnessKind::from(harness)]));
        }
    }
}
