mod agent;
mod automode;
mod autoresearch;
mod blueprint;
mod browser_handoff;
mod command;
mod config;
mod conversation;
mod current_cli;
mod discovery;
mod dream;
mod error;
mod event;
mod goal;
mod json_output;
mod session_awareness;
mod step_control;
mod swarm;
mod transport;

pub use agent::{Agent, JsonRunOptions, Run, RunResult, RunStatus};
pub use automode::*;
pub use autoresearch::*;
pub use blueprint::*;
pub use browser_handoff::*;
pub use command::format_slash_command;
pub use config::{
    AnswerOnlyProfile, BedrockApiMode, BedrockAuthMode, ChildNetworkPolicy, ClientContext, Config,
    FeatureFlagSettings, PromptOptions, ProviderName, ReasoningEffort, RuntimeProfile,
    SetupOnlyProfile, SetupTrafficClass, WorktreeMode, XaiAuthMode, ENV_AUTOHAND_ACCOUNT_ID,
    ENV_AUTOHAND_AI_API_KEY, ENV_AUTOHAND_AI_BASE_URL, ENV_AUTOHAND_AI_PLAN,
    ENV_AUTOHAND_AUTH_API_URL, ENV_AUTOHAND_AUTH_URL, ENV_AUTOHAND_CLIENT_NAME,
    ENV_AUTOHAND_CLI_PATH, ENV_AUTOHAND_DISABLE_AUTO_REPORT,
    ENV_AUTOHAND_FEATURE_AUTOHAND_INFERENCE, ENV_AUTOHAND_HOME, ENV_AUTOHAND_INFERENCE_ENABLED,
    ENV_AUTOHAND_MODEL, ENV_AUTOHAND_OFFLINE, ENV_AUTOHAND_PROVIDER, ENV_AUTOHAND_RUN_SETTINGS,
    ENV_AUTOHAND_SKIP_UPDATE_CHECK, ENV_AUTOHAND_SKIP_UPDATE_PROMPT,
    ENV_AUTOHAND_STREAM_TOOL_OUTPUT,
};
pub use conversation::*;
pub use current_cli::*;
pub use discovery::*;
pub use dream::*;
pub use error::{rpc_codes, Error, Result};
pub use event::{SdkEvent, TokenUsageStatus, TurnEndUsage};
pub use goal::*;
pub use json_output::{parse_json_text, StructuredOutputError};
pub use session_awareness::*;
pub use step_control::{
    has_tool_call, is_step_count, AgentStep, AgentStepToolCall, AgentStepToolResult, StepEndEvent,
    StopCondition, StopConditionContext,
};
pub use swarm::*;
pub use transport::AutohandSdk;

/// Performs idempotent eager initialization of the public SDK runtime.
pub fn initialize() {
    static SDK_RUNTIME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    SDK_RUNTIME.get_or_init(|| ());
}
