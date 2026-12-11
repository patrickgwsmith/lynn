use crate::agent_cli::AgentUser;
use crate::agent_cli::ModelInfo;
use crate::shell::ShellExecution;
use indexmap::IndexMap;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

pub struct Session {
    pub cwd: PathBuf,
    pub events: Vec<Event>,
    pub todos: Vec<Todo>,
    pub last_status: i32,
    pub live_commands: Vec<LiveCommand>,
    pub mode: PromptMode,
    pub detail: DisplayDetail,
    pub expanded_response_ids: BTreeSet<usize>,
    /// How many events ↓ has already replayed, so the next replay carries on
    /// from there.
    pub replayed_events: usize,
    /// The Pi model from the latest `pi.<model>?`, used by `pi?` and `pi!`.
    pub pi_model: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplayDetail {
    Compact,
    Expanded,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromptMode {
    Shell,
    FmReadOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffMode {
    Added,
    AddedAndRemoved,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedSelection {
    Explicit,
    ContentType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentAccess {
    ReadOnly,
    ReadWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReasoningEffort {
    Default,
    ExtraHigh,
    Maximum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentOutput {
    Final,
    Live,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentOptions {
    pub access: AgentAccess,
    pub user: AgentUser,
    pub effort: ReasoningEffort,
    pub output: AgentOutput,
}

impl AgentOptions {
    pub fn new(access: AgentAccess) -> Self {
        Self {
            access,
            user: AgentUser::Current,
            effort: ReasoningEffort::Default,
            output: AgentOutput::Final,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct AgentTask<'a> {
    pub task: &'a str,
    pub models: Vec<AgentModel>,
    pub options: AgentOptions,
}

#[derive(Clone)]
pub struct Todo {
    pub text: String,
    pub done: bool,
}

impl ReasoningEffort {
    pub fn level(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::ExtraHigh => Some("xhigh"),
            Self::Maximum => Some("max"),
        }
    }

    pub fn suffix_count(self) -> usize {
        match self {
            Self::Default => 1,
            Self::ExtraHigh => 2,
            Self::Maximum => 3,
        }
    }
}

impl AgentAccess {
    pub fn suffix(self) -> char {
        match self {
            Self::ReadOnly => '?',
            Self::ReadWrite => '!',
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::ReadWrite => "read-write",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentModel {
    Fm,
    Claude,
    Fable,
    Opus,
    Sonnet,
    Haiku,
    Codex,
    Astra,
    Sol,
    Luna,
    Terra,
    Pi,
    Fx,
    Agy,
    Neon,
    Flash,
    Jsc,
}

impl AgentModel {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "fm" => Some(Self::Fm),
            "claude" => Some(Self::Claude),
            "fable" => Some(Self::Fable),
            "opus" | "Opus" => Some(Self::Opus),
            "sonnet" => Some(Self::Sonnet),
            "haiku" => Some(Self::Haiku),
            "codex" => Some(Self::Codex),
            "astra" => Some(Self::Astra),
            "sol" => Some(Self::Sol),
            "luna" => Some(Self::Luna),
            "terra" => Some(Self::Terra),
            "pi" => Some(Self::Pi),
            "fx" => Some(Self::Fx),
            "agy" | "antigravity" => Some(Self::Agy),
            "neon" => Some(Self::Neon),
            "flash" => Some(Self::Flash),
            "jsc" if cfg!(target_os = "macos") => Some(Self::Jsc),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fm => "fm",
            Self::Claude => "claude",
            Self::Fable => "fable",
            Self::Opus => "opus",
            Self::Sonnet => "sonnet",
            Self::Haiku => "haiku",
            Self::Codex => "codex",
            Self::Astra => "astra",
            Self::Sol => "sol",
            Self::Luna => "luna",
            Self::Terra => "terra",
            Self::Pi => "pi",
            Self::Fx => "fx",
            Self::Agy => "agy",
            Self::Neon => "neon",
            Self::Flash => "flash",
            Self::Jsc => "jsc",
        }
    }

    /// The model name passed to Claude Code, Codex or agy; `None` uses the CLI default.
    pub fn backend_model(self) -> Option<&'static str> {
        match self {
            Self::Fable | Self::Opus | Self::Sonnet | Self::Haiku => Some(self.name()),
            Self::Sol => Some("gpt-6-sol"),
            Self::Astra => Some("gpt-6.2-astra"),
            Self::Luna => Some("gpt-6-luna"),
            Self::Terra => Some("gpt-5.6-terra"),
            Self::Flash => Some("gemini-3.8-flash-high"),
            Self::Neon => Some("gemini-4-neon"),
            Self::Fm | Self::Claude | Self::Codex | Self::Pi | Self::Fx | Self::Agy | Self::Jsc => {
                None
            }
        }
    }

    pub fn from_emoji(selector: &str) -> Option<Self> {
        match selector {
            "🎵" | "🎶" => Some(Self::Opus),
            "☀️" | "☀" => Some(Self::Sol),
            "🌙" => Some(Self::Luna),
            "🥧" => Some(Self::Pi),
            "🍎" => Some(Self::Fm),
            _ => None,
        }
    }

    pub fn supports_live(self) -> bool {
        matches!(
            self,
            Self::Claude
                | Self::Fable
                | Self::Opus
                | Self::Sonnet
                | Self::Haiku
                | Self::Codex
                | Self::Astra
                | Self::Sol
                | Self::Luna
                | Self::Terra
        )
    }
}

pub struct LiveCommand {
    pub id: usize,
    pub cwd: PathBuf,
    pub target: LiveTarget,
    pub output: String,
    pub error: Option<String>,
    pub last_run: Option<String>,
    pub last_refresh: Instant,
    pub revisions: Vec<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub enum LiveTarget {
    Shell {
        program: &'static str,
        command: String,
    },
    Head {
        url: String,
    },
    Feed {
        url: String,
        selection: FeedSelection,
    },
}

impl Resource {
    /// Whether this resource was loaded from `url`, directly or through redirects.
    pub fn answers(&self, url: &str) -> bool {
        self.body_url == url || self.redirect_targets.contains_key(url)
    }
}

impl LiveCommand {
    pub fn label(&self) -> String {
        match &self.target {
            LiveTarget::Shell { program, command } => format!("+ {program}? {command}"),
            LiveTarget::Head { url } => format!("+ HEAD {url}"),
            LiveTarget::Feed { url, selection } => match selection {
                FeedSelection::Explicit => format!("+ FEED {url}"),
                FeedSelection::ContentType => format!("+ {url}"),
            },
        }
    }
}

pub struct Resource {
    /// The URL whose response supplied the content; the base for relative links.
    pub body_url: String,
    /// Each URL that redirected, mapped to its destination, in the order followed.
    /// Every key was reached from a URL the user entered, so lookups match keys too.
    pub redirect_targets: IndexMap<String, String>,
    pub content_type: String,
    pub content: String,
}

#[allow(dead_code)] // Events are retained for later agent context.
pub enum Event {
    Command {
        input: String,
        status: i32,
        /// When the command started, for showing how long ago in the ↓ replay
        /// and when in the agent context. Wall-clock time, so it stays right
        /// across sleep.
        ran_at: SystemTime,
        /// When the command finished.
        finished_at: SystemTime,
    },
    /// A `# note`, numbered like results so `#n` can refer to it.
    Comment {
        id: usize,
        text: String,
    },
    AgentRequest {
        id: usize,
        input: String,
        access: AgentAccess,
        /// The account the request ran as, kept so `yes` replies as the same user.
        user: AgentUser,
        model: Option<String>,
        effort: ReasoningEffort,
        output: AgentOutput,
        /// The Pi model the request ran with, from `pi.<model>?`.
        pi_model: Option<String>,
        /// When the request was sent, for showing how long ago in expanded
        /// detail and when in the agent context. Wall-clock time, so it stays
        /// right across sleep.
        sent_at: SystemTime,
    },
    AgentResponse {
        id: usize,
        model: String,
        text: String,
        model_info: Option<ModelInfo>,
        /// How long the agent ran, not counting time queued.
        elapsed: Option<Duration>,
        /// When the agent started running, after any time queued.
        started_at: Option<SystemTime>,
    },
    Resource {
        id: usize,
        resource: Resource,
    },
    HttpHead {
        id: usize,
        url: String,
        output: String,
    },
}

pub enum Input<'a> {
    Help,
    Shell(&'a str),
    InteractiveShell(&'static str),
    HostShell {
        program: &'static str,
        command: &'a str,
        execution: ShellExecution,
    },
    Comment(&'a str),
    ShowTodos,
    Todo(&'a str),
    CompleteTodo(&'a str),
    LiveHostShell {
        program: &'static str,
        command: &'a str,
    },
    LiveHead(&'a str),
    LiveFeed(&'a str, FeedSelection),
    LiveDiff(DiffMode),
    Url(&'a str),
    Head(&'a str),
    EnterFm,
    LatestAgentResponse,
    /// `yes` replies to the latest agent answer; `yes #7` to answer 7.
    /// `yes!` gives the reply read-write access.
    Yes {
        id: Option<usize>,
        access: Option<AgentAccess>,
    },
    AgentReference {
        model: &'a str,
        access: Option<AgentAccess>,
        id: usize,
    },
    AgentNumberReference {
        id: usize,
    },
    WatchRevisionReference {
        id: usize,
        revision: usize,
    },
    Agents(AgentTask<'a>),
    UnavailableTarget {
        name: &'a str,
        access: AgentAccess,
    },
    InteractiveAgent {
        model: AgentModel,
        access: AgentAccess,
        effort: ReasoningEffort,
    },
    Reserved(&'a str),
}

impl Session {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            cwd: std::env::current_dir()?,
            events: Vec::new(),
            todos: Vec::new(),
            last_status: 0,
            live_commands: Vec::new(),
            mode: PromptMode::Shell,
            detail: DisplayDetail::Compact,
            expanded_response_ids: BTreeSet::new(),
            replayed_events: 0,
            pi_model: None,
        })
    }
}

pub fn classify(line: &str) -> Input<'_> {
    let line = line.trim_start();
    if let Some(rest) = line.strip_prefix("@staffer").and_then(agent_task) {
        match classify(rest) {
            Input::Agents(mut request) if !request.models.is_empty() => {
                request.options.user = AgentUser::Staffer;
                Input::Agents(request)
            }
            _ => Input::Reserved(line),
        }
    } else if line.trim_end() == "?" {
        Input::Help
    } else if line.trim_end() == "#" {
        Input::LatestAgentResponse
    } else if let Some((id, access)) = yes_reply(line.trim_end()) {
        Input::Yes { id, access }
    } else if line.trim_end() == "+" {
        Input::LiveDiff(DiffMode::Added)
    } else if line.trim_end() == "+-" {
        Input::LiveDiff(DiffMode::AddedAndRemoved)
    } else if let Some(url) = line
        .strip_prefix('+')
        .and_then(|rest| rest.trim_start().strip_prefix("HEAD"))
        .and_then(agent_task)
    {
        Input::LiveHead(url)
    } else if let Some(url) = line
        .strip_prefix('+')
        .and_then(|rest| rest.trim_start().strip_prefix("FEED"))
        .and_then(agent_task)
    {
        Input::LiveFeed(url, FeedSelection::Explicit)
    } else if let Some(url) = line
        .strip_prefix('+')
        .map(str::trim_start)
        .filter(|rest| rest.starts_with("https://") || rest.starts_with("http://"))
    {
        Input::LiveFeed(url.trim_end(), FeedSelection::ContentType)
    } else if line.trim_end() == "-" {
        Input::ShowTodos
    } else if let Some(rest) = line
        .strip_prefix("- [x] ")
        .or_else(|| line.strip_prefix("- [X] "))
    {
        Input::CompleteTodo(rest)
    } else if let Some(rest) = line.strip_prefix("- [ ] ") {
        Input::Todo(rest)
    } else if let Some(command) = line
        .strip_prefix('+')
        .and_then(|rest| shell_target(rest.trim_start(), "bash?"))
    {
        Input::LiveHostShell {
            program: "bash",
            command,
        }
    } else if let Some(command) = line
        .strip_prefix('+')
        .and_then(|rest| shell_target(rest.trim_start(), "zsh?"))
    {
        Input::LiveHostShell {
            program: "zsh",
            command,
        }
    } else if line.trim_end() == "fm?" {
        Input::EnterFm
    } else if let Some((model, access, id)) = agent_reference(line.trim_end()) {
        Input::AgentReference { model, access, id }
    } else if let Some((id, revision)) = watch_revision_reference(line.trim_end()) {
        Input::WatchRevisionReference { id, revision }
    } else if let Some(id) = agent_number_reference(line.trim_end()) {
        Input::AgentNumberReference { id }
    } else if let Some((models, task)) = multi_agent_request(line) {
        agents(task, models, AgentOptions::new(AgentAccess::ReadOnly))
    } else if let Some((models, effort, task)) = reasoning_multi_agent_request(line) {
        agents(
            task,
            models,
            AgentOptions {
                effort,
                ..AgentOptions::new(AgentAccess::ReadOnly)
            },
        )
    } else if let Some((model, task)) = live_agent_request(line) {
        agents(
            task,
            vec![model],
            AgentOptions {
                output: AgentOutput::Live,
                ..AgentOptions::new(AgentAccess::ReadWrite)
            },
        )
    } else if let Some((model, access, effort, task)) = reasoning_agent_request(line) {
        agents(
            task,
            vec![model],
            AgentOptions {
                effort,
                ..AgentOptions::new(access)
            },
        )
    } else if let Some((model, access, task)) = agent_request(line) {
        agents(task, vec![model], AgentOptions::new(access))
    } else if line.trim_end() == "bash!" {
        Input::InteractiveShell("bash")
    } else if line.trim_end() == "zsh!" {
        Input::InteractiveShell("zsh")
    } else if let Some(command) = shell_target(line, "bash!") {
        Input::HostShell {
            program: "bash",
            command,
            execution: ShellExecution::CurrentUser,
        }
    } else if let Some(command) = shell_target(line, "zsh!") {
        Input::HostShell {
            program: "zsh",
            command,
            execution: ShellExecution::CurrentUser,
        }
    } else if let Some(command) = shell_target(line, "bash?") {
        Input::HostShell {
            program: "bash",
            command,
            execution: ShellExecution::Staffer,
        }
    } else if let Some(command) = shell_target(line, "zsh?") {
        Input::HostShell {
            program: "zsh",
            command,
            execution: ShellExecution::Staffer,
        }
    } else if let Some(rest) = line.strip_prefix('?') {
        agents(
            rest.trim(),
            Vec::new(),
            AgentOptions::new(AgentAccess::ReadOnly),
        )
    } else if let Some(rest) = line.strip_prefix('!') {
        agents(
            rest.trim(),
            Vec::new(),
            AgentOptions::new(AgentAccess::ReadWrite),
        )
    } else if let Some(rest) = line.strip_prefix('#') {
        Input::Comment(rest.trim())
    } else if let Some(rest) = line.strip_prefix("HEAD").and_then(agent_task) {
        Input::Head(rest)
    } else if line.starts_with("https://") || line.starts_with("http://") {
        Input::Url(line.trim_end())
    } else if let Some((model, access, effort)) = reasoning_agent_selector(line.trim_end()) {
        Input::InteractiveAgent {
            model,
            access,
            effort,
        }
    } else if let Some((name, access)) = named_target(line) {
        if let Some(model) =
            AgentModel::parse(name).filter(|_| line.split_whitespace().nth(1).is_none())
        {
            // A bare agent opens interactively: `?` read-only, `!` read-write.
            if model == AgentModel::Fm {
                Input::EnterFm
            } else {
                Input::InteractiveAgent {
                    model,
                    access,
                    effort: ReasoningEffort::Default,
                }
            }
        } else {
            Input::UnavailableTarget { name, access }
        }
    } else if line.starts_with('+')
        || line.starts_with("-?")
        || line.starts_with('@')
        || line
            .split_whitespace()
            .next()
            .is_some_and(|selector| selector.ends_with("?!"))
    {
        Input::Reserved(line)
    } else {
        Input::Shell(line)
    }
}

/// `pi.<model>? task` chooses Pi's model: returns the model and the line from `?` or `!` on.
pub fn pi_model_selector(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start().strip_prefix("pi.")?;
    let (model, selector) = rest.split_at(rest.find(['?', '!'])?);
    (!model.is_empty() && !model.contains(char::is_whitespace)).then_some((model, selector))
}

fn yes_reply(line: &str) -> Option<(Option<usize>, Option<AgentAccess>)> {
    let (selector, rest) = line.split_once(' ').unwrap_or((line, ""));
    let access = match selector {
        "yes" => None,
        "yes!" => Some(AgentAccess::ReadWrite),
        _ => return None,
    };
    let rest = rest.trim();
    let id = if rest.is_empty() {
        None
    } else {
        Some(agent_number_reference(rest)?)
    };
    Some((id, access))
}

pub fn agents(task: &str, models: Vec<AgentModel>, options: AgentOptions) -> Input<'_> {
    Input::Agents(AgentTask {
        task,
        models,
        options,
    })
}

fn live_agent_request(line: &str) -> Option<(AgentModel, &str)> {
    let (selector, task) = line.split_once(char::is_whitespace)?;
    let model = AgentModel::parse(selector.strip_suffix("?!")?)?;
    model
        .supports_live()
        .then_some((model, task.trim()))
        .filter(|(_, task)| !task.is_empty())
}

fn agent_request(line: &str) -> Option<(AgentModel, AgentAccess, &str)> {
    let (selector, task) = line.split_once(char::is_whitespace)?;
    let (model, access) = if let Some(model) = AgentModel::from_emoji(selector) {
        (model, AgentAccess::ReadOnly)
    } else if let Some(model) = selector.strip_suffix('?') {
        (AgentModel::parse(model)?, AgentAccess::ReadOnly)
    } else {
        (
            AgentModel::parse(selector.strip_suffix('!')?)?,
            AgentAccess::ReadWrite,
        )
    };
    (!task.trim().is_empty()).then_some((model, access, task.trim()))
}

fn reasoning_agent_request(line: &str) -> Option<(AgentModel, AgentAccess, ReasoningEffort, &str)> {
    let (selector, task) = line.split_once(char::is_whitespace)?;
    let (model, access, effort) = reasoning_agent_selector(selector)?;
    (!task.trim().is_empty()).then_some((model, access, effort, task.trim()))
}

fn reasoning_agent_selector(selector: &str) -> Option<(AgentModel, AgentAccess, ReasoningEffort)> {
    if let Some(model) = selector.strip_suffix("???") {
        Some((
            AgentModel::parse(model)?,
            AgentAccess::ReadOnly,
            ReasoningEffort::Maximum,
        ))
    } else if let Some(model) = selector.strip_suffix("??") {
        Some((
            AgentModel::parse(model)?,
            AgentAccess::ReadOnly,
            ReasoningEffort::ExtraHigh,
        ))
    } else if let Some(model) = selector.strip_suffix("!!!") {
        Some((
            AgentModel::parse(model)?,
            AgentAccess::ReadWrite,
            ReasoningEffort::Maximum,
        ))
    } else {
        Some((
            AgentModel::parse(selector.strip_suffix("!!")?)?,
            AgentAccess::ReadWrite,
            ReasoningEffort::ExtraHigh,
        ))
    }
}

fn multi_agent_request(line: &str) -> Option<(Vec<AgentModel>, &str)> {
    let space = line.find(char::is_whitespace)?;
    let names = line[..space].strip_suffix('?')?;
    let models = names
        .split('/')
        .map(AgentModel::parse)
        .collect::<Option<Vec<_>>>()?;
    let task = line[space..].trim();
    (models.len() > 1 && !task.is_empty()).then_some((models, task))
}

fn reasoning_multi_agent_request(line: &str) -> Option<(Vec<AgentModel>, ReasoningEffort, &str)> {
    let (selector, task) = line.split_once(char::is_whitespace)?;
    let (names, effort) = if let Some(names) = selector.strip_suffix("???") {
        (names, ReasoningEffort::Maximum)
    } else {
        (selector.strip_suffix("??")?, ReasoningEffort::ExtraHigh)
    };
    let models = names
        .split('/')
        .map(AgentModel::parse)
        .collect::<Option<Vec<_>>>()?;
    (models.len() > 1 && !task.trim().is_empty()).then_some((models, effort, task.trim()))
}

pub fn is_agent_model(model: &str) -> bool {
    AgentModel::parse(model).is_some()
}

fn canonical_agent_model(model: &str) -> &str {
    match AgentModel::parse(model) {
        Some(agent) => agent.name(),
        None => model,
    }
}

pub fn agent_reference(token: &str) -> Option<(&str, Option<AgentAccess>, usize)> {
    let (name, number) = token.split_once('#')?;
    let (model, access) = if let Some(model) = name.strip_suffix("?!") {
        (model, Some(AgentAccess::ReadWrite))
    } else if let Some(model) = name.strip_suffix("???") {
        (model, Some(AgentAccess::ReadOnly))
    } else if let Some(model) = name.strip_suffix("??") {
        (model, Some(AgentAccess::ReadOnly))
    } else if let Some(model) = name.strip_suffix("!!!") {
        (model, Some(AgentAccess::ReadWrite))
    } else if let Some(model) = name.strip_suffix("!!") {
        (model, Some(AgentAccess::ReadWrite))
    } else if let Some(model) = name.strip_suffix('?') {
        (model, Some(AgentAccess::ReadOnly))
    } else if let Some(model) = name.strip_suffix('!') {
        (model, Some(AgentAccess::ReadWrite))
    } else {
        (name, None)
    };
    if !is_agent_model(model) {
        return None;
    }
    Some((
        canonical_agent_model(model),
        access,
        parse_agent_id(number)?,
    ))
}

/// Words that could be session references, with their byte offsets in `text`.
/// URL words are skipped so fragments and paths are not read as references.
pub fn reference_tokens(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let is_token_char = |character: char| {
        character.is_ascii_alphanumeric() || matches!(character, '#' | '.' | '_' | '-' | '?' | '!')
    };
    text.split_whitespace()
        .filter(|word| !word.contains("://"))
        .flat_map(move |word| {
            let word_start = word.as_ptr() as usize - text.as_ptr() as usize;
            word.split(move |character: char| !is_token_char(character))
                .map(move |raw| {
                    let start = word_start + (raw.as_ptr() as usize - word.as_ptr() as usize);
                    (start, raw.trim_end_matches(['.', '?', '!']))
                })
        })
        .filter(|(_, token)| !token.is_empty())
}

/// Whether `token` has the shape of a reply, result or watch revision reference.
pub fn is_reference(token: &str) -> bool {
    watch_revision_reference(token).is_some()
        || agent_reference(token).is_some()
        || agent_number_reference(token).is_some()
}

pub fn agent_number_reference(token: &str) -> Option<usize> {
    let number = token.strip_prefix('#')?;
    // Six digits reads as a hex colour like #123456, not a reference.
    if number.len() == 6 {
        return None;
    }
    parse_agent_id(number)
}

pub fn watch_revision_reference(token: &str) -> Option<(usize, usize)> {
    let (id, revision) = token.strip_prefix('#')?.split_once('.')?;
    Some((parse_agent_id(id)?, parse_agent_id(revision)?))
}

fn parse_agent_id(number: &str) -> Option<usize> {
    if number.is_empty()
        || number.starts_with('0')
        || !number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let id = number.parse().ok()?;
    (id > 0).then_some(id)
}

fn named_target(line: &str) -> Option<(&str, AgentAccess)> {
    let prefix = line.split_whitespace().next()?;
    let (name, access) = if let Some(name) = prefix.strip_suffix('?') {
        (name, AgentAccess::ReadOnly)
    } else {
        (prefix.strip_suffix('!')?, AgentAccess::ReadWrite)
    };
    if name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    {
        return None;
    }
    Some((name, access))
}

fn agent_task(rest: &str) -> Option<&str> {
    if rest.starts_with(char::is_whitespace) {
        Some(rest.trim())
    } else {
        None
    }
}

fn shell_target<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(prefix)?;
    if rest.is_empty() || rest.starts_with(char::is_whitespace) {
        Some(rest.trim_start())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        agent_number_reference, agent_reference, classify, pi_model_selector,
        watch_revision_reference, AgentAccess, AgentModel, AgentOptions, AgentOutput, AgentTask,
        DiffMode, Input, ReasoningEffort,
    };
    use crate::agent_cli::AgentUser;
    use crate::shell::ShellExecution;

    fn request(line: &str) -> Option<AgentTask<'_>> {
        match classify(line) {
            Input::Agents(request) => Some(request),
            _ => None,
        }
    }

    fn expected<'a>(
        task: &'a str,
        models: &[AgentModel],
        options: AgentOptions,
    ) -> Option<AgentTask<'a>> {
        Some(AgentTask {
            task,
            models: models.to_vec(),
            options,
        })
    }

    fn read_only() -> AgentOptions {
        AgentOptions::new(AgentAccess::ReadOnly)
    }

    fn read_write() -> AgentOptions {
        AgentOptions::new(AgentAccess::ReadWrite)
    }

    #[test]
    fn live_claude_request_is_write_access_and_referenceable() {
        let live = AgentOptions {
            output: AgentOutput::Live,
            ..read_write()
        };
        assert_eq!(
            request("opus?! Add a test"),
            expected("Add a test", &[AgentModel::Opus], live)
        );
        assert_eq!(
            request("@staffer opus?! Add a test"),
            expected(
                "Add a test",
                &[AgentModel::Opus],
                AgentOptions {
                    user: AgentUser::Staffer,
                    ..live
                }
            )
        );
        assert_eq!(
            agent_reference("opus?!#7"),
            Some(("opus", Some(AgentAccess::ReadWrite), 7))
        );
        assert_eq!(
            request("sol?! Add a test"),
            expected("Add a test", &[AgentModel::Sol], live)
        );
        assert_eq!(
            request("luna?! inspect"),
            expected("inspect", &[AgentModel::Luna], live)
        );
        assert!(matches!(classify("pi?! inspect"), Input::Reserved(_)));
    }

    #[test]
    fn pasted_multiline_agent_task_is_one_request() {
        assert_eq!(
            request("opus? Explain this:\nfirst line\nsecond line"),
            expected(
                "Explain this:\nfirst line\nsecond line",
                &[AgentModel::Opus],
                read_only()
            )
        );
    }

    #[test]
    fn repeated_suffixes_request_effort_without_changing_access() {
        for (line, model, access, effort) in [
            (
                "opus?? inspect",
                AgentModel::Opus,
                AgentAccess::ReadOnly,
                ReasoningEffort::ExtraHigh,
            ),
            (
                "Opus??? inspect",
                AgentModel::Opus,
                AgentAccess::ReadOnly,
                ReasoningEffort::Maximum,
            ),
            (
                "sol!! inspect",
                AgentModel::Sol,
                AgentAccess::ReadWrite,
                ReasoningEffort::ExtraHigh,
            ),
            (
                "luna!!! inspect",
                AgentModel::Luna,
                AgentAccess::ReadWrite,
                ReasoningEffort::Maximum,
            ),
        ] {
            assert_eq!(
                request(line),
                expected(
                    "inspect",
                    &[model],
                    AgentOptions {
                        effort,
                        ..AgentOptions::new(access)
                    }
                )
            );
        }
        assert_eq!(
            request("@staffer opus?? inspect"),
            expected(
                "inspect",
                &[AgentModel::Opus],
                AgentOptions {
                    user: AgentUser::Staffer,
                    effort: ReasoningEffort::ExtraHigh,
                    ..read_only()
                }
            )
        );
        assert!(matches!(
            classify("opus??"),
            Input::InteractiveAgent {
                model: AgentModel::Opus,
                access: AgentAccess::ReadOnly,
                effort: ReasoningEffort::ExtraHigh
            }
        ));
        assert_eq!(
            agent_reference("opus??#3"),
            Some(("opus", Some(AgentAccess::ReadOnly), 3))
        );
        assert_eq!(
            agent_reference("sol!!!#4"),
            Some(("sol", Some(AgentAccess::ReadWrite), 4))
        );
        assert_eq!(
            request("opus/luna?? compare"),
            expected(
                "compare",
                &[AgentModel::Opus, AgentModel::Luna],
                AgentOptions {
                    effort: ReasoningEffort::ExtraHigh,
                    ..read_only()
                }
            )
        );
    }

    #[test]
    fn agent_reply_reference_is_explicit_syntax() {
        assert!(matches!(
            classify("codex?#3"),
            Input::AgentReference {
                model: "codex",
                access: Some(AgentAccess::ReadOnly),
                id: 3
            }
        ));
        assert_eq!(
            agent_reference("claude!#12"),
            Some(("claude", Some(AgentAccess::ReadWrite), 12))
        );
        assert_eq!(agent_reference("claude#12"), Some(("claude", None, 12)));
        assert_eq!(agent_reference("codex#0"), None);
        assert_eq!(agent_reference("codex#3x"), None);
        assert_eq!(agent_reference("issue#3"), None);
        assert!(matches!(
            classify("#3"),
            Input::AgentNumberReference { id: 3 }
        ));
        assert!(matches!(classify("#"), Input::LatestAgentResponse));
        assert!(matches!(
            classify("yes"),
            Input::Yes {
                id: None,
                access: None
            }
        ));
        assert!(matches!(
            classify("yes #7"),
            Input::Yes {
                id: Some(7),
                access: None
            }
        ));
        assert!(matches!(
            classify("yes! #7"),
            Input::Yes {
                id: Some(7),
                access: Some(AgentAccess::ReadWrite)
            }
        ));
        assert!(matches!(classify("yesterday"), Input::Shell(_)));
        assert_eq!(
            pi_model_selector("pi.qwen3.5-9b? why"),
            Some(("qwen3.5-9b", "? why"))
        );
        assert_eq!(
            pi_model_selector("pi.kapitsa/qwen3.5-9b!"),
            Some(("kapitsa/qwen3.5-9b", "!"))
        );
        assert_eq!(pi_model_selector("pi? why"), None);
        assert_eq!(pi_model_selector("pi.? why"), None);
        assert_eq!(pi_model_selector("pi.a b? why"), None);
        assert!(matches!(classify("yes please"), Input::Shell(_)));
        assert_eq!(agent_number_reference("#12"), Some(12));
        assert_eq!(agent_number_reference("#0"), None);
        assert_eq!(agent_number_reference("#3x"), None);
        assert_eq!(agent_number_reference("#011627"), None);
        assert_eq!(agent_number_reference("#123456"), None);
        assert_eq!(agent_number_reference("#12345"), Some(12345));
        assert_eq!(watch_revision_reference("#3.2"), Some((3, 2)));
        assert_eq!(watch_revision_reference("#3.0"), None);
        assert!(matches!(
            classify("#3.2"),
            Input::WatchRevisionReference { id: 3, revision: 2 }
        ));
        assert!(matches!(classify("# note"), Input::Comment("note")));
    }

    #[test]
    fn bare_dash_lists_todos() {
        assert!(matches!(classify("-"), Input::ShowTodos));
        assert!(matches!(classify("-   "), Input::ShowTodos));
        assert!(matches!(
            classify("- [ ] write docs"),
            Input::Todo("write docs")
        ));
    }

    #[test]
    fn fm_prefixes_are_explicit() {
        assert_eq!(
            request("fm? explain"),
            expected("explain", &[AgentModel::Fm], read_only())
        );
        assert_eq!(
            request("fm! fix"),
            expected("fix", &[AgentModel::Fm], read_write())
        );
        assert!(matches!(classify("fm?file"), Input::Shell("fm?file")));
        assert!(matches!(classify("fm!file"), Input::Shell("fm!file")));
    }

    #[test]
    fn claude_question_is_an_agent_request() {
        assert_eq!(
            request("claude? explain the parser"),
            expected("explain the parser", &[AgentModel::Claude], read_only())
        );
        assert!(matches!(
            classify("claude?file"),
            Input::Shell("claude?file")
        ));
        assert_eq!(
            request("claude! fix the parser"),
            expected("fix the parser", &[AgentModel::Claude], read_write())
        );
    }

    #[test]
    fn jsc_is_an_agent_only_on_macos() {
        assert_eq!(super::is_agent_model("jsc"), cfg!(target_os = "macos"));
    }

    #[test]
    fn codex_pi_fx_and_agy_questions_are_agent_requests() {
        for name in ["codex", "pi", "fx", "agy"] {
            let model = AgentModel::parse(name).unwrap();
            assert_eq!(
                request(&format!("{name}? inspect this")),
                expected("inspect this", &[model], read_only())
            );
            assert_eq!(
                request(&format!("{name}! fix this")),
                expected("fix this", &[model], read_write())
            );
        }
        assert_eq!(
            request("codex! Please add LICENSE with Apache-2.0 with my full name"),
            expected(
                "Please add LICENSE with Apache-2.0 with my full name",
                &[AgentModel::Codex],
                read_write()
            )
        );
    }

    #[test]
    fn claude_model_aliases_are_agent_requests() {
        for name in ["fable", "opus", "sonnet", "haiku"] {
            let model = AgentModel::parse(name).unwrap();
            assert_eq!(
                request(&format!("{name}? inspect this")),
                expected("inspect this", &[model], read_only())
            );
            assert_eq!(
                request(&format!("{name}! fix this")),
                expected("fix this", &[model], read_write())
            );
        }
    }

    #[test]
    fn flash_is_an_agy_model_alias() {
        assert_eq!(
            request("flash? inspect this"),
            expected("inspect this", &[AgentModel::Flash], read_only())
        );
        assert_eq!(
            request("flash! fix this"),
            expected("fix this", &[AgentModel::Flash], read_write())
        );
        assert_eq!(
            AgentModel::Flash.backend_model(),
            Some("gemini-3.8-flash-high")
        );
        assert_eq!(AgentModel::Agy.backend_model(), None);
    }

    #[test]
    fn capitalized_opus_uses_the_opus_model() {
        assert_eq!(
            request("Opus? inspect this"),
            expected("inspect this", &[AgentModel::Opus], read_only())
        );
        assert_eq!(
            request("Opus! fix this"),
            expected("fix this", &[AgentModel::Opus], read_write())
        );
        assert!(matches!(
            classify("Opus?"),
            Input::InteractiveAgent {
                model: AgentModel::Opus,
                access: AgentAccess::ReadOnly,
                effort: ReasoningEffort::Default
            }
        ));
        assert_eq!(
            request("Opus/luna? compare"),
            expected(
                "compare",
                &[AgentModel::Opus, AgentModel::Luna],
                read_only()
            )
        );
        assert_eq!(
            agent_reference("Opus?#3"),
            Some(("opus", Some(AgentAccess::ReadOnly), 3))
        );
    }

    #[test]
    fn codex_model_aliases_are_agent_requests() {
        for name in ["astra", "sol", "luna", "terra", "neon"] {
            let model = AgentModel::parse(name).unwrap();
            assert_eq!(
                request(&format!("{name}? inspect this")),
                expected("inspect this", &[model], read_only())
            );
            assert_eq!(
                request(&format!("{name}! fix this")),
                expected("fix this", &[model], read_write())
            );
        }
        assert_eq!(AgentModel::Astra.backend_model(), Some("gpt-6.2-astra"));
        assert_eq!(AgentModel::Neon.backend_model(), Some("gemini-4-neon"));
    }

    #[test]
    fn emoji_aliases_are_read_only_agent_requests() {
        for (selector, model) in [
            ("🎵", "opus"),
            ("🎶", "opus"),
            ("☀️", "sol"),
            ("☀", "sol"),
            ("🌙", "luna"),
            ("🥧", "pi"),
            ("🍎", "fm"),
        ] {
            assert_eq!(
                request(&format!("{selector} inspect this")),
                expected(
                    "inspect this",
                    &[AgentModel::parse(model).unwrap()],
                    read_only()
                )
            );
        }
        assert!(matches!(classify("☀️inspect"), Input::Shell(_)));
        assert!(matches!(classify("🌙inspect"), Input::Shell(_)));
        assert!(matches!(classify("🎵inspect"), Input::Shell(_)));
        assert!(matches!(classify("🎶inspect"), Input::Shell(_)));
        assert!(matches!(classify("🥧inspect"), Input::Shell(_)));
        assert!(matches!(classify("🍎inspect"), Input::Shell(_)));
    }

    #[test]
    fn slash_prefix_asks_multiple_agents_the_same_task() {
        assert_eq!(
            request("opus/luna? what replaces tree?"),
            expected(
                "what replaces tree?",
                &[AgentModel::Opus, AgentModel::Luna],
                read_only()
            )
        );
        assert_eq!(
            request("fm/sol/sonnet? inspect this"),
            expected(
                "inspect this",
                &[AgentModel::Fm, AgentModel::Sol, AgentModel::Sonnet],
                read_only()
            )
        );
        assert_eq!(
            request("opus? luna? inspect this"),
            expected("luna? inspect this", &[AgentModel::Opus], read_only())
        );
    }

    #[test]
    fn staffer_prefix_wraps_agent_requests_only() {
        let staffer = AgentOptions {
            user: AgentUser::Staffer,
            ..read_only()
        };
        assert_eq!(
            request("@staffer opus? Is there a LICENSE?"),
            expected("Is there a LICENSE?", &[AgentModel::Opus], staffer)
        );
        assert_eq!(
            request("@staffer codex! add LICENSE"),
            expected(
                "add LICENSE",
                &[AgentModel::Codex],
                AgentOptions {
                    access: AgentAccess::ReadWrite,
                    ..staffer
                }
            )
        );
        assert!(matches!(classify("@staffer ? explain"), Input::Reserved(_)));
        assert!(matches!(
            classify("@staffer git status"),
            Input::Reserved(_)
        ));
    }

    #[test]
    fn live_shell_commands_are_classified() {
        assert!(matches!(classify("+"), Input::LiveDiff(DiffMode::Added)));
        assert!(matches!(
            classify("  +  "),
            Input::LiveDiff(DiffMode::Added)
        ));
        assert!(matches!(
            classify("+-"),
            Input::LiveDiff(DiffMode::AddedAndRemoved)
        ));
        assert!(matches!(
            classify("+ bash? git status"),
            Input::LiveHostShell {
                program: "bash",
                command: "git status"
            }
        ));
        assert!(matches!(
            classify("+bash? ls"),
            Input::LiveHostShell {
                program: "bash",
                command: "ls"
            }
        ));
        assert!(matches!(
            classify("+ zsh? pwd"),
            Input::LiveHostShell {
                program: "zsh",
                command: "pwd"
            }
        ));
        assert!(matches!(
            classify("+ git status"),
            Input::Reserved("+ git status")
        ));
        assert!(matches!(
            classify("+ git log"),
            Input::Reserved("+ git log")
        ));
    }

    #[test]
    fn live_head_is_classified_and_labeled() {
        assert!(matches!(
            classify("+ HEAD https://github.com/patrickgwsmith/lynn"),
            Input::LiveHead("https://github.com/patrickgwsmith/lynn")
        ));
        assert!(matches!(
            classify("+HEAD https://example.com/"),
            Input::LiveHead("https://example.com/")
        ));
        let live = super::LiveCommand {
            id: 1,
            cwd: std::path::PathBuf::from("/tmp"),
            target: super::LiveTarget::Head {
                url: "https://example.com/".into(),
            },
            output: String::new(),
            error: None,
            last_run: None,
            last_refresh: std::time::Instant::now(),
            revisions: Vec::new(),
        };
        assert_eq!(live.label(), "+ HEAD https://example.com/");
    }

    #[test]
    fn atom_urls_can_be_watched_explicitly_or_by_content_type() {
        assert!(matches!(
            classify("+ FEED https://example.com/main.atom"),
            Input::LiveFeed(
                "https://example.com/main.atom",
                super::FeedSelection::Explicit
            )
        ));
        assert!(matches!(
            classify("+ https://example.com/main.atom"),
            Input::LiveFeed(
                "https://example.com/main.atom",
                super::FeedSelection::ContentType
            )
        ));
    }

    #[test]
    fn bare_fm_question_enters_mode() {
        assert!(matches!(classify("fm?"), Input::EnterFm));
    }

    #[test]
    fn bare_question_shows_help() {
        assert!(matches!(classify("?"), Input::Help));
        assert!(matches!(classify("  ?  "), Input::Help));
        assert_eq!(request("? explain"), expected("explain", &[], read_only()));
    }

    #[test]
    fn named_shell_commands_keep_their_script() {
        assert!(matches!(
            classify("  bash!  "),
            Input::InteractiveShell("bash")
        ));
        assert!(matches!(classify("zsh!"), Input::InteractiveShell("zsh")));
        assert!(matches!(
            classify("bash! echo a | tr a b"),
            Input::HostShell {
                program: "bash",
                command: "echo a | tr a b",
                execution: ShellExecution::CurrentUser
            }
        ));
        assert!(matches!(
            classify("zsh! printf '%s\\n' *.rs"),
            Input::HostShell {
                program: "zsh",
                command: "printf '%s\\n' *.rs",
                execution: ShellExecution::CurrentUser
            }
        ));
        assert!(matches!(
            classify("bash? git status"),
            Input::HostShell {
                program: "bash",
                command: "git status",
                execution: ShellExecution::Staffer
            }
        ));
        assert!(matches!(
            classify("zsh? pwd"),
            Input::HostShell {
                program: "zsh",
                command: "pwd",
                execution: ShellExecution::Staffer
            }
        ));
        assert!(matches!(classify("bash!file"), Input::Shell("bash!file")));
        assert!(matches!(classify("zsh!file"), Input::Shell("zsh!file")));
        assert!(matches!(classify("bash?file"), Input::Shell("bash?file")));
        assert!(matches!(classify("zsh?file"), Input::Shell("zsh?file")));
    }

    #[test]
    fn unknown_named_targets_do_not_become_shell_commands() {
        assert!(matches!(
            classify("unknownagent? explain the failure"),
            Input::UnavailableTarget {
                name: "unknownagent",
                access: AgentAccess::ReadOnly
            }
        ));
        assert!(matches!(
            classify("unknownagent! fix it"),
            Input::UnavailableTarget {
                name: "unknownagent",
                access: AgentAccess::ReadWrite
            }
        ));
        assert!(matches!(
            classify("foo?"),
            Input::UnavailableTarget {
                name: "foo",
                access: AgentAccess::ReadOnly
            }
        ));
        assert!(matches!(classify("foo?bar"), Input::Shell("foo?bar")));
        assert!(matches!(
            classify("./foo? task"),
            Input::Shell("./foo? task")
        ));
    }

    #[test]
    fn bare_agent_opens_interactively() {
        assert!(matches!(
            classify("opus?"),
            Input::InteractiveAgent {
                model: AgentModel::Opus,
                access: AgentAccess::ReadOnly,
                effort: ReasoningEffort::Default
            }
        ));
        assert!(matches!(
            classify("  codex!  "),
            Input::InteractiveAgent {
                model: AgentModel::Codex,
                access: AgentAccess::ReadWrite,
                effort: ReasoningEffort::Default
            }
        ));
        assert!(matches!(classify("fm?"), Input::EnterFm));
        assert!(matches!(classify("fm!"), Input::EnterFm));
    }

    #[test]
    fn bare_url_is_a_resource_request() {
        assert!(matches!(
            classify("https://example.com/spec"),
            Input::Url("https://example.com/spec")
        ));
    }

    #[test]
    fn head_url_is_a_diagnostic_request() {
        assert!(matches!(
            classify("HEAD https://example.com/"),
            Input::Head("https://example.com/")
        ));
        assert!(matches!(
            classify("head file.txt"),
            Input::Shell("head file.txt")
        ));
    }
}
