use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

const RESTRICTED_MAX_EVENTS: usize = 256;
const RESTRICTED_MAX_EVENT_BYTES: usize = 64 * 1024;
const RESTRICTED_MAX_STDOUT_BYTES: usize = 1024 * 1024;
const RESTRICTED_MAX_STDERR_BYTES: usize = 8 * 1024;

pub const ENV_AUTOHAND_CLI_PATH: &str = "AUTOHAND_CLI_PATH";
pub const ENV_AUTOHAND_HOME: &str = "AUTOHAND_HOME";
pub const ENV_AUTOHAND_PROVIDER: &str = "AUTOHAND_PROVIDER";
pub const ENV_AUTOHAND_RUN_SETTINGS: &str = "AUTOHAND_RUN_SETTINGS";
pub const ENV_AUTOHAND_STREAM_TOOL_OUTPUT: &str = "AUTOHAND_STREAM_TOOL_OUTPUT";
pub const ENV_AUTOHAND_AI_API_KEY: &str = "AUTOHAND_AI_API_KEY";
pub const ENV_AUTOHAND_AI_BASE_URL: &str = "AUTOHAND_AI_BASE_URL";
pub const ENV_AUTOHAND_AI_PLAN: &str = "AUTOHAND_AI_PLAN";
pub const ENV_AUTOHAND_AUTH_URL: &str = "AUTOHAND_AUTH_URL";
pub const ENV_AUTOHAND_AUTH_API_URL: &str = "AUTOHAND_AUTH_API_URL";
pub const ENV_AUTOHAND_ACCOUNT_ID: &str = "AUTOHAND_ACCOUNT_ID";
pub const ENV_AUTOHAND_OFFLINE: &str = "AUTOHAND_OFFLINE";
pub const ENV_AUTOHAND_SKIP_UPDATE_CHECK: &str = "AUTOHAND_SKIP_UPDATE_CHECK";
pub const ENV_AUTOHAND_SKIP_UPDATE_PROMPT: &str = "AUTOHAND_SKIP_UPDATE_PROMPT";
pub const ENV_AUTOHAND_DISABLE_AUTO_REPORT: &str = "AUTOHAND_DISABLE_AUTO_REPORT";
pub const ENV_AUTOHAND_FEATURE_AUTOHAND_INFERENCE: &str = "AUTOHAND_FEATURE_AUTOHAND_INFERENCE";
pub const ENV_AUTOHAND_INFERENCE_ENABLED: &str = "AUTOHAND_INFERENCE_ENABLED";
pub const ENV_AUTOHAND_MODEL: &str = "AUTOHAND_MODEL";
pub const ENV_AUTOHAND_CLIENT_NAME: &str = "AUTOHAND_CLIENT_NAME";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientContext {
    Cli,
    Vscode,
    Browser,
    Chrome,
    Slack,
    Api,
    Restricted,
    Blueprint,
}

impl ClientContext {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Vscode => "vscode",
            Self::Browser => "browser",
            Self::Chrome => "chrome",
            Self::Slack => "slack",
            Self::Api => "api",
            Self::Restricted => "restricted",
            Self::Blueprint => "blueprint",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeMode {
    Enabled,
    Named(String),
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    None,
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl ReasoningEffort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum XaiAuthMode {
    ApiKey,
    Oauth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BedrockApiMode {
    Converse,
    OpenaiChat,
    OpenaiResponses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BedrockAuthMode {
    AwsCredentials,
    BedrockApiKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupTrafficClass {
    AutohandDeviceAuthorization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildNetworkPolicy {
    Inherit,
    DenyAll,
    SetupOnly(SetupTrafficClass),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerOnlyProfile {
    private: (),
}

impl AnswerOnlyProfile {
    pub fn blueprint() -> Self {
        Self { private: () }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupOnlyProfile {
    traffic: SetupTrafficClass,
}

impl SetupOnlyProfile {
    pub fn autohand_device_authorization() -> Self {
        Self {
            traffic: SetupTrafficClass::AutohandDeviceAuthorization,
        }
    }

    pub fn traffic(&self) -> SetupTrafficClass {
        self.traffic
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeProfile {
    Interactive,
    AnswerOnly(AnswerOnlyProfile),
    SetupOnly(SetupOnlyProfile),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderName {
    AutohandAi,
    OpenRouter,
    Anthropic,
    Ollama,
    LlamaCpp,
    OpenAi,
    Mlx,
    LlmGateway,
    Azure,
    Zai,
    Sakana,
    Xai,
    Cerebras,
    DeepSeek,
    VertexAi,
    Nvidia,
    Bedrock,
    BlueprintLocal,
    Extension(String),
    Custom(String),
}

const BUILT_IN_PROVIDERS: [ProviderName; 17] = [
    ProviderName::AutohandAi,
    ProviderName::OpenRouter,
    ProviderName::Anthropic,
    ProviderName::Ollama,
    ProviderName::LlamaCpp,
    ProviderName::OpenAi,
    ProviderName::Mlx,
    ProviderName::LlmGateway,
    ProviderName::Azure,
    ProviderName::Zai,
    ProviderName::Sakana,
    ProviderName::VertexAi,
    ProviderName::Xai,
    ProviderName::Cerebras,
    ProviderName::Nvidia,
    ProviderName::DeepSeek,
    ProviderName::Bedrock,
];

impl ProviderName {
    pub fn all_built_in() -> &'static [ProviderName] {
        &BUILT_IN_PROVIDERS
    }

    pub fn custom_id(id: impl AsRef<str>) -> Self {
        let trimmed = id.as_ref().trim().trim_start_matches("custom:");
        Self::Custom(format!("custom:{trimmed}"))
    }

    pub fn extension_id(id: impl AsRef<str>) -> Self {
        let trimmed = id.as_ref().trim().trim_start_matches("extension:");
        Self::Extension(format!("extension:{trimmed}"))
    }

    pub fn is_custom_scoped(&self) -> bool {
        matches!(self, Self::Custom(v) if v.starts_with("custom:") && v.len() > "custom:".len())
    }

    pub fn is_extension_scoped(&self) -> bool {
        matches!(self, Self::Extension(v) if v.starts_with("extension:") && v.len() > "extension:".len())
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::AutohandAi => "autohandai",
            Self::OpenRouter => "openrouter",
            Self::Anthropic => "anthropic",
            Self::Ollama => "ollama",
            Self::LlamaCpp => "llamacpp",
            Self::OpenAi => "openai",
            Self::Mlx => "mlx",
            Self::LlmGateway => "llmgateway",
            Self::Azure => "azure",
            Self::Zai => "zai",
            Self::Sakana => "sakana",
            Self::Xai => "xai",
            Self::Cerebras => "cerebras",
            Self::DeepSeek => "deepseek",
            Self::VertexAi => "vertexai",
            Self::Nvidia => "nvidia",
            Self::Bedrock => "bedrock",
            Self::BlueprintLocal => "blueprint-local",
            Self::Extension(value) => value,
            Self::Custom(value) => value,
        }
    }
}

impl std::str::FromStr for ProviderName {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value.trim() {
            "autohandai" => Self::AutohandAi,
            "openrouter" => Self::OpenRouter,
            "anthropic" => Self::Anthropic,
            "ollama" => Self::Ollama,
            "llamacpp" => Self::LlamaCpp,
            "openai" => Self::OpenAi,
            "mlx" => Self::Mlx,
            "llmgateway" => Self::LlmGateway,
            "azure" => Self::Azure,
            "zai" => Self::Zai,
            "sakana" => Self::Sakana,
            "xai" => Self::Xai,
            "cerebras" => Self::Cerebras,
            "deepseek" => Self::DeepSeek,
            "vertexai" => Self::VertexAi,
            "nvidia" => Self::Nvidia,
            "bedrock" => Self::Bedrock,
            "blueprint-local" => Self::BlueprintLocal,
            other if other.starts_with("extension:") => Self::Extension(other.to_owned()),
            other => Self::Custom(other.to_owned()),
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureFlagSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_overrides: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_v2: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aws_bedrock_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slash_goal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_usage_status: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental_fork: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental_clone: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental_handoff: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub cwd: Option<PathBuf>,
    pub cli_path: Option<PathBuf>,
    pub debug: bool,
    pub timeout: Duration,
    pub unrestricted: bool,
    pub bare: bool,
    pub idle_logout: Option<bool>,
    pub auto_mode: bool,
    pub auto_skill: bool,
    pub auto_commit: bool,
    pub context_compact: Option<bool>,
    pub persist_session: bool,
    pub session_id: Option<String>,
    pub resume: bool,
    pub continue_session: bool,
    pub fork: bool,
    pub session_path: Option<PathBuf>,
    pub auto_save_interval: Option<u32>,
    pub agents_md: Option<bool>,
    pub agents_md_create: bool,
    pub agents_md_path: Option<PathBuf>,
    pub agents_md_auto_update: bool,
    pub max_tokens: Option<u64>,
    pub compression_threshold: Option<f64>,
    pub summarization_threshold: Option<f64>,
    pub max_iterations: Option<u32>,
    pub max_runtime_minutes: Option<u32>,
    pub max_requests: Option<u32>,
    pub max_duration_seconds: Option<u64>,
    /// Deprecated in CLI-3; prefer `max_iterations`, `max_runtime_minutes`, `max_tokens`, or `max_duration_seconds`.
    pub max_cost: Option<f64>,
    pub no_daemon: bool,
    pub offline: bool,
    pub ephemeral: bool,
    pub worktree: Option<WorktreeMode>,
    pub client_context: Option<String>,
    pub restricted: bool,
    pub plan: bool,
    pub allowed_tools: Vec<String>,
    pub disallowed_tools: Vec<String>,
    pub search_engine: Option<String>,
    pub profile: Option<String>,
    pub config_overrides: Vec<String>,
    pub dream: Option<bool>,
    pub browser: Option<bool>,
    pub sdk_session_reference: Option<String>,
    pub sdk_resume_last: bool,
    pub run_settings: Option<Value>,
    pub reasoning_effort: Option<ReasoningEffort>,
    pub xai_auth_mode: Option<XaiAuthMode>,
    pub bedrock_api_mode: Option<BedrockApiMode>,
    pub bedrock_auth_mode: Option<BedrockAuthMode>,
    pub model: Option<String>,
    pub temperature: Option<f64>,
    pub system_prompt: Option<String>,
    pub append_system_prompt: Option<String>,
    pub system_prompt_file: Option<PathBuf>,
    pub append_system_prompt_file: Option<PathBuf>,
    pub display_language: Option<String>,
    pub mcp_config: Option<PathBuf>,
    pub agents: Option<PathBuf>,
    pub plugin_dir: Option<PathBuf>,
    pub yolo: Option<String>,
    pub yolo_timeout_seconds: Option<u32>,
    pub additional_directories: Vec<PathBuf>,
    pub skills: Vec<String>,
    pub skill_sources: Vec<String>,
    pub install_missing_skills: bool,
    pub provider: Option<ProviderName>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub autohand_ai_plan: Option<String>,
    pub features: Option<FeatureFlagSettings>,
    pub extra_args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub runtime_profile: RuntimeProfile,
    pub clear_environment: bool,
    pub network_policy: ChildNetworkPolicy,
    pub environment_allowlist: BTreeSet<String>,
    pub max_events: usize,
    pub max_event_bytes: usize,
    pub max_stdout_bytes: usize,
    pub max_stderr_bytes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cwd: None,
            cli_path: None,
            debug: false,
            timeout: Duration::from_secs(300),
            unrestricted: false,
            bare: false,
            idle_logout: None,
            auto_mode: false,
            auto_skill: false,
            auto_commit: false,
            context_compact: None,
            persist_session: false,
            session_id: None,
            resume: false,
            continue_session: false,
            fork: false,
            session_path: None,
            auto_save_interval: None,
            agents_md: None,
            agents_md_create: false,
            agents_md_path: None,
            agents_md_auto_update: false,
            max_tokens: None,
            compression_threshold: None,
            summarization_threshold: None,
            max_iterations: None,
            max_runtime_minutes: None,
            max_requests: None,
            max_duration_seconds: None,
            max_cost: None,
            no_daemon: false,
            offline: false,
            ephemeral: false,
            worktree: None,
            client_context: None,
            restricted: false,
            plan: false,
            allowed_tools: Vec::new(),
            disallowed_tools: Vec::new(),
            search_engine: None,
            profile: None,
            config_overrides: Vec::new(),
            dream: None,
            browser: None,
            sdk_session_reference: None,
            sdk_resume_last: false,
            run_settings: None,
            reasoning_effort: None,
            xai_auth_mode: None,
            bedrock_api_mode: None,
            bedrock_auth_mode: None,
            model: None,
            temperature: None,
            system_prompt: None,
            append_system_prompt: None,
            system_prompt_file: None,
            append_system_prompt_file: None,
            display_language: None,
            mcp_config: None,
            agents: None,
            plugin_dir: None,
            yolo: None,
            yolo_timeout_seconds: None,
            additional_directories: Vec::new(),
            skills: Vec::new(),
            skill_sources: Vec::new(),
            install_missing_skills: false,
            provider: None,
            api_key: None,
            base_url: None,
            autohand_ai_plan: None,
            features: None,
            extra_args: Vec::new(),
            env: BTreeMap::new(),
            runtime_profile: RuntimeProfile::Interactive,
            clear_environment: false,
            network_policy: ChildNetworkPolicy::Inherit,
            environment_allowlist: BTreeSet::new(),
            max_events: RESTRICTED_MAX_EVENTS,
            max_event_bytes: RESTRICTED_MAX_EVENT_BYTES,
            max_stdout_bytes: RESTRICTED_MAX_STDOUT_BYTES,
            max_stderr_bytes: RESTRICTED_MAX_STDERR_BYTES,
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        let mut config = Self::default();
        if let Ok(path) = std::env::var("AUTOHAND_CLI_PATH") {
            if !path.is_empty() {
                config.cli_path = Some(path.into());
            }
        }
        if let Ok(key) = std::env::var("AUTOHAND_AI_API_KEY") {
            if !key.is_empty() {
                config.provider = Some(ProviderName::AutohandAi);
                config.api_key = Some(key);
            }
        }
        config.base_url = std::env::var("AUTOHAND_AI_BASE_URL")
            .ok()
            .filter(|v| !v.is_empty());
        config.autohand_ai_plan = std::env::var("AUTOHAND_AI_PLAN")
            .ok()
            .filter(|v| !v.is_empty());
        config
    }

    pub fn with_cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    pub fn with_cli_path(mut self, cli_path: impl Into<PathBuf>) -> Self {
        self.cli_path = Some(cli_path.into());
        self
    }

    pub fn with_answer_only_profile(mut self, profile: AnswerOnlyProfile) -> Self {
        self.runtime_profile = RuntimeProfile::AnswerOnly(profile);
        self.clear_environment = true;
        self.network_policy = ChildNetworkPolicy::DenyAll;
        self
    }

    pub fn with_setup_only_profile(mut self, profile: SetupOnlyProfile) -> Self {
        self.network_policy = ChildNetworkPolicy::SetupOnly(profile.traffic());
        self.runtime_profile = RuntimeProfile::SetupOnly(profile);
        self.clear_environment = true;
        self
    }

    pub fn allow_environment(mut self, name: impl Into<String>) -> Self {
        self.environment_allowlist.insert(name.into());
        self
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    pub fn with_instructions(mut self, instructions: impl Into<String>) -> Self {
        let instructions = instructions.into();
        self.append_system_prompt = Some(match self.append_system_prompt {
            Some(existing) if !existing.is_empty() => format!("{existing}\n\n{instructions}"),
            _ => instructions,
        });
        self
    }

    pub fn with_skill(mut self, skill: impl Into<String>) -> Self {
        self.skills.push(skill.into());
        self
    }

    pub fn cli_args(&self) -> Vec<String> {
        let mut args = vec!["--mode".to_string(), "rpc".to_string()];
        match self.runtime_profile {
            RuntimeProfile::Interactive => {}
            RuntimeProfile::AnswerOnly(_) => {
                args.extend([
                    "--answer-only".to_owned(),
                    "--restricted".to_owned(),
                    "--client-context".to_owned(),
                    "blueprint".to_owned(),
                ]);
            }
            RuntimeProfile::SetupOnly(_) => {
                args.extend([
                    "--setup-only".to_owned(),
                    "--restricted".to_owned(),
                    "--client-context".to_owned(),
                    "blueprint".to_owned(),
                ]);
            }
        }
        if let Some(cwd) = &self.cwd {
            args.push("--path".to_string());
            args.push(cwd.display().to_string());
        }
        push_flag(&mut args, self.bare, "--bare");
        push_flag(&mut args, self.unrestricted, "--unrestricted");
        if self.runtime_profile == RuntimeProfile::Interactive {
            push_flag(&mut args, self.restricted, "--restricted");
            if let Some(ctx) = self.client_context.as_deref() {
                let normalized = if ctx == "chrome" { "browser" } else { ctx };
                push_value(&mut args, "--client-context", Some(normalized));
            }
        }
        push_flag(&mut args, self.auto_mode, "--auto-mode");
        push_flag(&mut args, self.auto_skill, "--auto-skill");
        push_flag(&mut args, self.auto_commit, "--auto-commit");
        push_flag(&mut args, self.no_daemon, "--no-daemon");
        push_flag(&mut args, self.offline, "--offline");
        push_flag(&mut args, self.ephemeral, "--ephemeral");
        match &self.worktree {
            Some(WorktreeMode::Enabled) => args.push("--worktree".to_string()),
            Some(WorktreeMode::Named(name)) if !name.trim().is_empty() => {
                args.push("--worktree".to_string());
                args.push(name.clone());
            }
            Some(WorktreeMode::Named(_)) => args.push("--worktree".to_string()),
            Some(WorktreeMode::Disabled) => args.push("--no-worktree".to_string()),
            None => {}
        }
        push_flag(&mut args, self.plan, "--plan");
        if self.idle_logout == Some(false) {
            args.push("--no-idle-logout".into());
        }
        match self.context_compact {
            Some(true) => args.push("--context-compact".to_string()),
            Some(false) => args.push("--no-context-compact".to_string()),
            None => {}
        }
        push_flag(&mut args, self.persist_session, "--persist-session");
        push_value(&mut args, "--session-id", self.session_id.as_deref());
        push_flag(&mut args, self.resume, "--resume");
        push_flag(&mut args, self.continue_session, "--continue");
        push_flag(&mut args, self.fork, "--fork");
        push_value(
            &mut args,
            "--session-path",
            self.session_path
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_value(
            &mut args,
            "--sdk-session-reference",
            self.sdk_session_reference.as_deref(),
        );
        push_flag(&mut args, self.sdk_resume_last, "--sdk-resume-last");
        push_value(&mut args, "--auto-save-interval", self.auto_save_interval);
        match self.agents_md {
            Some(true) => args.push("--agents-md".into()),
            Some(false) => args.push("--no-agents-md".into()),
            None => {}
        }
        push_flag(&mut args, self.agents_md_create, "--agents-md-create");
        push_value(
            &mut args,
            "--agents-md-path",
            self.agents_md_path
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_flag(
            &mut args,
            self.agents_md_auto_update,
            "--agents-md-auto-update",
        );
        push_value(&mut args, "--max-tokens", self.max_tokens);
        push_value(
            &mut args,
            "--compression-threshold",
            self.compression_threshold,
        );
        push_value(
            &mut args,
            "--summarization-threshold",
            self.summarization_threshold,
        );
        if !self.skills.is_empty() {
            args.push("--skills".into());
            args.push(self.skills.join(","));
        }
        if !self.skill_sources.is_empty() {
            args.push("--skill-sources".into());
            args.push(self.skill_sources.join(","));
        }
        push_flag(
            &mut args,
            self.install_missing_skills,
            "--install-missing-skills",
        );
        if !self.allowed_tools.is_empty() {
            args.push("--allowed-tools".into());
            args.push(self.allowed_tools.join(","));
        }
        if !self.disallowed_tools.is_empty() {
            args.push("--disallowed-tools".into());
            args.push(self.disallowed_tools.join(","));
        }
        push_value(&mut args, "--max-iterations", self.max_iterations);
        push_value(&mut args, "--max-runtime", self.max_runtime_minutes);
        push_value(&mut args, "--max-requests", self.max_requests);
        push_value(&mut args, "--max-duration", self.max_duration_seconds);
        push_value(&mut args, "--max-cost", self.max_cost);
        push_value(&mut args, "--search-engine", self.search_engine.as_deref());
        push_value(&mut args, "--profile", self.profile.as_deref());
        for setting in &self.config_overrides {
            if !setting.is_empty() {
                args.push("--set".into());
                args.push(setting.clone());
            }
        }
        match self.dream {
            Some(true) => {
                args.push("--dream".into());
                args.push("on".into());
            }
            Some(false) => args.push("--no-dream".into()),
            None => {}
        }
        match self.browser {
            Some(true) => args.push("--browser".into()),
            Some(false) => args.push("--no-browser".into()),
            None => {}
        }
        if self.effective_run_settings().is_some() {
            args.push("--sdk-settings-version".into());
            args.push("1".into());
        }
        push_value(
            &mut args,
            "--display-language",
            self.display_language.as_deref(),
        );
        push_value(&mut args, "--sys-prompt", self.system_prompt.as_deref());
        push_value(
            &mut args,
            "--append-sys-prompt",
            self.append_system_prompt.as_deref(),
        );
        push_value(
            &mut args,
            "--system-prompt-file",
            self.system_prompt_file
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_value(
            &mut args,
            "--append-system-prompt-file",
            self.append_system_prompt_file
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_value(
            &mut args,
            "--mcp-config",
            self.mcp_config
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_value(
            &mut args,
            "--agents",
            self.agents.as_ref().map(|p| p.to_string_lossy()).as_deref(),
        );
        push_value(
            &mut args,
            "--plugin-dir",
            self.plugin_dir
                .as_ref()
                .map(|p| p.to_string_lossy())
                .as_deref(),
        );
        push_value(&mut args, "--model", self.model.as_deref());
        push_value(&mut args, "--temperature", self.temperature);
        push_value(&mut args, "--yolo", self.yolo.as_deref());
        push_value(&mut args, "--yolo-timeout", self.yolo_timeout_seconds);
        for directory in &self.additional_directories {
            args.push("--add-dir".to_string());
            args.push(directory.display().to_string());
        }
        if self.runtime_profile == RuntimeProfile::Interactive {
            args.extend(self.extra_args.iter().cloned());
        }
        args
    }

    pub fn cli_env(&self) -> BTreeMap<String, String> {
        let mut env = BTreeMap::new();
        if self.runtime_profile == RuntimeProfile::Interactive {
            env.insert(ENV_AUTOHAND_STREAM_TOOL_OUTPUT.into(), "1".into());
        }
        if self.provider == Some(ProviderName::AutohandAi) {
            env.insert(
                ENV_AUTOHAND_AI_PLAN.into(),
                self.autohand_ai_plan
                    .clone()
                    .unwrap_or_else(|| "cloud".into()),
            );
            if let Some(value) = &self.api_key {
                env.insert(ENV_AUTOHAND_AI_API_KEY.into(), value.clone());
            }
            if let Some(value) = &self.base_url {
                env.insert(ENV_AUTOHAND_AI_BASE_URL.into(), value.clone());
            }
        }
        if let Some(settings) = self.effective_run_settings() {
            if let Ok(encoded) = serde_json::to_string(&settings) {
                env.insert(ENV_AUTOHAND_RUN_SETTINGS.into(), encoded);
            }
        }
        env.extend(self.env.clone());
        if let Some(provider) = &self.provider {
            env.insert(ENV_AUTOHAND_PROVIDER.into(), provider.as_str().into());
        }
        env
    }

    pub fn effective_run_settings(&self) -> Option<Value> {
        let mut merged = match &self.run_settings {
            Some(Value::Object(obj)) if !obj.is_empty() => obj.clone(),
            Some(other) if !other.is_null() => {
                let mut m = Map::new();
                m.insert("settings".into(), other.clone());
                m
            }
            _ => Map::new(),
        };

        if let Some(provider) = &self.provider {
            let is_legacy_autohand_only = *provider == ProviderName::AutohandAi
                && self.reasoning_effort.is_none()
                && merged.is_empty();
            if !is_legacy_autohand_only {
                let mut section = Map::new();
                if let Some(effort) = self.reasoning_effort {
                    section.insert(
                        "reasoningEffort".into(),
                        Value::String(effort.as_str().into()),
                    );
                }
                if let Some(key) = &self.api_key {
                    let key_field = if *provider == ProviderName::VertexAi {
                        "authToken"
                    } else {
                        "apiKey"
                    };
                    section.insert(key_field.into(), Value::String(key.clone()));
                    match provider {
                        ProviderName::AutohandAi | ProviderName::OpenAi | ProviderName::Xai => {
                            section.insert("authMode".into(), Value::String("api-key".into()));
                        }
                        ProviderName::Azure => {
                            section.insert("authMethod".into(), Value::String("api-key".into()));
                        }
                        ProviderName::Bedrock => {
                            section
                                .insert("authMode".into(), Value::String("bedrock-api-key".into()));
                        }
                        _ => {}
                    }
                }
                if let Some(url) = &self.base_url {
                    let url_field =
                        if matches!(provider, ProviderName::VertexAi | ProviderName::Bedrock) {
                            "endpoint"
                        } else {
                            "baseUrl"
                        };
                    section.insert(url_field.into(), Value::String(url.clone()));
                }
                match provider {
                    ProviderName::Xai => {
                        if let Some(mode) = self.xai_auth_mode {
                            if let Ok(v) = serde_json::to_value(mode) {
                                section.insert("authMode".into(), v);
                            }
                        }
                    }
                    ProviderName::Bedrock => {
                        if let Some(api_mode) = self.bedrock_api_mode {
                            if let Ok(v) = serde_json::to_value(api_mode) {
                                section.insert("apiMode".into(), v);
                            }
                        }
                        if let Some(auth_mode) = self.bedrock_auth_mode {
                            if let Ok(v) = serde_json::to_value(auth_mode) {
                                section.insert("authMode".into(), v);
                            }
                        }
                    }
                    _ => {}
                }
                if !section.is_empty() {
                    if let Some(model) = &self.model {
                        section.insert("model".into(), Value::String(model.clone()));
                    }
                    let id = provider.as_str();
                    if let Some(custom_name) = id.strip_prefix("custom:") {
                        merge_json_map(
                            &mut merged,
                            "customProviders",
                            Map::from_iter([(custom_name.to_owned(), Value::Object(section))]),
                        );
                    } else if id.starts_with("extension:") {
                        merge_json_map(
                            &mut merged,
                            "extensionProviders",
                            Map::from_iter([(id.to_owned(), Value::Object(section))]),
                        );
                    } else {
                        merge_json_map(&mut merged, id, section);
                    }
                }
            }
        }

        (!merged.is_empty()).then_some(Value::Object(merged))
    }

    pub(crate) fn inherited_environment(&self) -> BTreeMap<String, String> {
        let mut names = self.environment_allowlist.clone();
        if self.clear_environment {
            for name in minimal_environment_names() {
                names.insert((*name).to_owned());
            }
        }
        names
            .into_iter()
            .filter_map(|name| std::env::var(&name).ok().map(|value| (name, value)))
            .collect()
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self.runtime_profile {
            RuntimeProfile::Interactive => {
                if self.network_policy != ChildNetworkPolicy::Inherit {
                    return Err(
                        "interactive profile requires ChildNetworkPolicy::Inherit".to_owned()
                    );
                }
            }
            RuntimeProfile::AnswerOnly(_) => {
                if !self.clear_environment {
                    return Err("answer-only profile must clear the child environment".to_owned());
                }
                if self.network_policy != ChildNetworkPolicy::DenyAll {
                    return Err("answer-only profile requires deny-all child egress".to_owned());
                }
                self.validate_restricted_profile("answer-only")?;
            }
            RuntimeProfile::SetupOnly(profile) => {
                if !self.clear_environment {
                    return Err("setup-only profile must clear the child environment".to_owned());
                }
                if self.network_policy != ChildNetworkPolicy::SetupOnly(profile.traffic()) {
                    return Err(
                        "setup-only profile requires the device-authorization network policy"
                            .to_owned(),
                    );
                }
                self.validate_restricted_profile("setup-only")?;
            }
        }
        if self.max_events == 0
            || self.max_event_bytes == 0
            || self.max_stdout_bytes == 0
            || self.max_stderr_bytes == 0
        {
            return Err("output limits must all be greater than zero".to_owned());
        }
        Ok(())
    }

    fn validate_restricted_profile(&self, profile: &str) -> Result<(), String> {
        if !self.extra_args.is_empty() {
            return Err(format!("{profile} does not accept extra_args"));
        }
        if self.cwd.is_some()
            || self.debug
            || self.unrestricted
            || self.bare
            || self.idle_logout.is_some()
            || self.auto_mode
            || self.auto_skill
            || self.auto_commit
            || self.context_compact.is_some()
            || self.persist_session
            || self.session_id.is_some()
            || self.resume
            || self.continue_session
            || self.fork
            || self.session_path.is_some()
            || self.auto_save_interval.is_some()
            || self.agents_md.is_some()
            || self.agents_md_create
            || self.agents_md_path.is_some()
            || self.agents_md_auto_update
            || self.max_tokens.is_some()
            || self.compression_threshold.is_some()
            || self.summarization_threshold.is_some()
            || self.max_iterations.is_some()
            || self.max_runtime_minutes.is_some()
            || self.max_requests.is_some()
            || self.max_duration_seconds.is_some()
            || self.max_cost.is_some()
            || self.no_daemon
            || self.offline
            || self.ephemeral
            || self.worktree.is_some()
            || self.client_context.is_some()
            || self.restricted
            || self.plan
            || !self.allowed_tools.is_empty()
            || !self.disallowed_tools.is_empty()
            || self.search_engine.is_some()
            || self.profile.is_some()
            || !self.config_overrides.is_empty()
            || self.dream.is_some()
            || self.browser.is_some()
            || self.sdk_session_reference.is_some()
            || self.sdk_resume_last
            || self.run_settings.is_some()
            || self.reasoning_effort.is_some()
            || self.xai_auth_mode.is_some()
            || self.bedrock_api_mode.is_some()
            || self.bedrock_auth_mode.is_some()
            || self.model.is_some()
            || self.temperature.is_some()
            || self.system_prompt.is_some()
            || self.append_system_prompt.is_some()
            || self.system_prompt_file.is_some()
            || self.append_system_prompt_file.is_some()
            || self.display_language.is_some()
            || self.mcp_config.is_some()
            || self.agents.is_some()
            || self.plugin_dir.is_some()
            || self.yolo.is_some()
            || self.yolo_timeout_seconds.is_some()
            || !self.additional_directories.is_empty()
            || !self.skills.is_empty()
            || !self.skill_sources.is_empty()
            || self.install_missing_skills
            || self.provider.is_some()
            || self.api_key.is_some()
            || self.base_url.is_some()
            || self.autohand_ai_plan.is_some()
            || self.features.is_some()
            || !self.env.is_empty()
        {
            return Err(format!(
                "{profile} accepts only its closed profile, CLI path, timeout, output limits, and explicit environment allowlist"
            ));
        }
        if self.environment_allowlist.iter().any(|name| {
            name.is_empty()
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        }) {
            return Err(format!(
                "{profile} environment allowlist contains an invalid variable name"
            ));
        }
        if let Some(name) = self
            .environment_allowlist
            .iter()
            .find(|name| restricted_environment_name_is_forbidden(name))
        {
            return Err(format!(
                "{profile} environment allowlist cannot restore behavior-changing variable {name}"
            ));
        }
        if self.max_events > RESTRICTED_MAX_EVENTS
            || self.max_event_bytes > RESTRICTED_MAX_EVENT_BYTES
            || self.max_stdout_bytes > RESTRICTED_MAX_STDOUT_BYTES
            || self.max_stderr_bytes > RESTRICTED_MAX_STDERR_BYTES
        {
            return Err(format!(
                "{profile} output limits may be tightened but not relaxed"
            ));
        }
        Ok(())
    }
}

fn restricted_environment_name_is_forbidden(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.starts_with("AUTOHAND_")
        || matches!(
            name.as_str(),
            "ALL_PROXY"
                | "HTTP_PROXY"
                | "HTTPS_PROXY"
                | "NO_PROXY"
                | "BUN_OPTIONS"
                | "NODE_OPTIONS"
                | "NODE_EXTRA_CA_CERTS"
                | "NODE_TLS_REJECT_UNAUTHORIZED"
                | "SSL_CERT_DIR"
                | "SSL_CERT_FILE"
                | "SSLKEYLOGFILE"
                | "CURL_CA_BUNDLE"
                | "LD_PRELOAD"
                | "LD_AUDIT"
                | "LD_LIBRARY_PATH"
                | "DYLD_INSERT_LIBRARIES"
                | "DYLD_FRAMEWORK_PATH"
                | "DYLD_FALLBACK_FRAMEWORK_PATH"
                | "DYLD_FALLBACK_LIBRARY_PATH"
                | "DYLD_LIBRARY_PATH"
        )
}

#[cfg(unix)]
fn minimal_environment_names() -> &'static [&'static str] {
    &["HOME", "PATH", "TMPDIR"]
}

#[cfg(windows)]
fn minimal_environment_names() -> &'static [&'static str] {
    &[
        "APPDATA",
        "LOCALAPPDATA",
        "PATH",
        "SYSTEMROOT",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "WINDIR",
    ]
}

#[derive(Debug, Clone, Default)]
pub struct PromptOptions {
    pub context: Option<Value>,
    pub images: Vec<Value>,
    pub thinking_level: Option<String>,
    pub extra: Map<String, Value>,
    /// Host predicates, evaluated with OR semantics after each persisted tool step.
    pub stop_when: Vec<crate::StopCondition>,
}

impl PromptOptions {
    pub(crate) fn to_params(&self, message: impl Into<String>) -> Value {
        let mut params = Map::new();
        params.insert("message".to_string(), Value::String(message.into()));
        if let Some(context) = &self.context {
            params.insert("context".to_string(), context.clone());
        }
        if !self.images.is_empty() {
            params.insert("images".to_string(), Value::Array(self.images.clone()));
        }
        if let Some(thinking_level) = &self.thinking_level {
            params.insert(
                "thinkingLevel".to_string(),
                Value::String(thinking_level.clone()),
            );
        }
        for (key, value) in &self.extra {
            params.insert(key.clone(), value.clone());
        }
        if !self.stop_when.is_empty() {
            params.insert("stopWhen".into(), serde_json::json!({"mode": "host"}));
        }
        Value::Object(params)
    }
}

fn push_flag(args: &mut Vec<String>, enabled: bool, flag: &str) {
    if enabled {
        args.push(flag.to_string());
    }
}

fn push_value<T: ToString>(args: &mut Vec<String>, flag: &str, value: Option<T>) {
    if let Some(value) = value {
        args.push(flag.to_string());
        args.push(value.to_string());
    }
}

fn merge_json_map(target: &mut Map<String, Value>, key: &str, overlay: Map<String, Value>) {
    match target.get_mut(key) {
        Some(Value::Object(existing)) => {
            for (k, v) in overlay {
                match (existing.get_mut(&k), v) {
                    (Some(Value::Object(child)), Value::Object(src_child)) => {
                        for (ck, cv) in src_child {
                            child.insert(ck, cv);
                        }
                    }
                    (_, v) => {
                        existing.insert(k, v);
                    }
                }
            }
        }
        _ => {
            target.insert(key.to_owned(), Value::Object(overlay));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, ProviderName};

    #[test]
    fn builds_cli_args_from_options() {
        let mut config = Config::default()
            .with_model("fantail2")
            .with_skill("rust")
            .with_instructions("Prefer small Rust modules.")
            .with_cwd("/tmp/autohand-rust-sdk");
        config.unrestricted = true;
        config.context_compact = Some(false);

        let args = config.cli_args();
        assert!(args.contains(&"--mode".to_string()));
        assert!(args.contains(&"rpc".to_string()));
        assert!(args
            .windows(2)
            .any(|pair| { pair == ["--path".to_string(), "/tmp/autohand-rust-sdk".to_string()] }));
        assert!(args.contains(&"--unrestricted".to_string()));
        assert!(args.contains(&"--no-context-compact".to_string()));
        assert!(args.contains(&"fantail2".to_string()));
        assert!(args.contains(&"rust".to_string()));
        assert!(args.contains(&"Prefer small Rust modules.".to_string()));
    }

    #[test]
    fn builds_current_runtime_flags_and_autohand_ai_environment() {
        let mut config = Config {
            bare: true,
            idle_logout: Some(false),
            fork: true,
            agents_md: Some(false),
            skill_sources: vec!["user".into(), "project".into()],
            install_missing_skills: true,
            display_language: Some("pt-BR".into()),
            system_prompt_file: Some("system.md".into()),
            append_system_prompt_file: Some("append.md".into()),
            mcp_config: Some("mcp.json".into()),
            agents: Some("agents.json".into()),
            plugin_dir: Some("plugins".into()),
            provider: Some(ProviderName::AutohandAi),
            api_key: Some("key".into()),
            base_url: Some("https://api".into()),
            ..Default::default()
        };
        let args = config.cli_args();
        for expected in [
            "--bare",
            "--no-idle-logout",
            "--fork",
            "--no-agents-md",
            "--skill-sources",
            "user,project",
            "--install-missing-skills",
            "--display-language",
            "pt-BR",
            "--system-prompt-file",
            "system.md",
            "--append-system-prompt-file",
            "append.md",
            "--mcp-config",
            "mcp.json",
            "--agents",
            "agents.json",
            "--plugin-dir",
            "plugins",
        ] {
            assert!(
                args.contains(&expected.into()),
                "missing {expected}: {args:?}"
            );
        }
        config.env.insert("AUTOHAND_AI_PLAN".into(), "max".into());
        let env = config.cli_env();
        assert_eq!(
            env.get("AUTOHAND_PROVIDER").map(String::as_str),
            Some("autohandai")
        );
        assert_eq!(
            env.get("AUTOHAND_AI_API_KEY").map(String::as_str),
            Some("key")
        );
        assert_eq!(
            env.get("AUTOHAND_AI_BASE_URL").map(String::as_str),
            Some("https://api")
        );
        assert_eq!(env.get("AUTOHAND_AI_PLAN").map(String::as_str), Some("max"));
    }
}
