# API Reference

## Step control

`Agent::send_with_options(prompt, PromptOptions)` and
`Agent::run_with_options(prompt, PromptOptions)` accept `stop_when`, a vector of
`StopCondition` values. `is_step_count` and `has_tool_call` create common conditions.
`SdkEvent::step_end()` decodes `StepEndEvent`; `RunResult::steps` contains persisted
tool steps and `RunStatus::Stopped` identifies a resumable pause.

`AutohandSdk::prompt` waits for terminal completion and returns the original RPC
response. Prompt and stream APIs serialize turns, including cleanup. See
[step control](step-control.md) for cancellation and failure behavior.

## `Config`

Configuration used to start the Autohand CLI subprocess.

Common fields:

- `cwd`: working directory for the agent.
- `cli_path`: optional Autohand CLI binary path.
- `debug`: print CLI diagnostic output.
- `timeout`: JSON-RPC request timeout.
- `model`: model override passed to the CLI.
- `skills`: skills passed to the CLI.
- `append_system_prompt`: additional system instructions.
- `unrestricted`, `auto_mode`, `auto_skill`, `auto_commit`: execution mode flags.
- `context_compact`: enable or disable context compaction.
- `yolo`, `yolo_timeout_seconds`: unattended permission policy.
- `runtime_profile`: mutually exclusive interactive, answer-only, or setup-only
  execution.
- `clear_environment`, `environment_allowlist`, `network_policy`: child
  isolation controls.
- `max_events`, `max_event_bytes`, `max_stdout_bytes`, `max_stderr_bytes`:
  hard capture limits.

Helpers:

```rust
let config = Config::from_env()
    .with_cwd(".")
    .with_model("fantail2")
    .with_skill("rust")
    .with_instructions("Prefer small, typed Rust APIs.");
```

## `AutohandSdk`

Low-level JSON-RPC wrapper.

`autohand_sdk::initialize()` is an optional, idempotent eager-initialization
hook. Normal SDK construction works without calling it explicitly; the startup
benchmark uses it to isolate public crate initialization in a fresh process.

Important methods:

- `start()` / `stop()`
- `request(method, params)`
- `prompt(message, options)`
- `stream_prompt(message, options)`
- `interrupt()`
- `reset()`
- `set_plan_mode(enabled)`
- `set_permission_mode(mode)`
- `set_model(model)`
- `get_state()`
- `get_messages()`
- `runtime_facts()`
- `run_answer<T>(envelope, schema, limits)`
- `begin_autohand_login()` / `poll_autohand_login(session)` /
  `cancel_autohand_login(session)`
- `create_browser_handoff(params)`
- `attach_browser_handoff(params)`
- `attach_latest_browser_handoff()`
- `start_automode(params)`
- `get_automode_status()`
- `pause_automode()`
- `resume_automode()`
- `cancel_automode(params)`
- `get_automode_log(params)`
- `permission_response(request_id, decision)`
- `start_autoresearch(params)` / `get_autoresearch_status()` / `stop_autoresearch()`
- `get_autoresearch_history()` / `replay_autoresearch(params)`
- `rescore_autoresearch(params)` / `compare_autoresearch(params)`
- `get_autoresearch_pareto()` / `pin_autoresearch(params)` / `prune_autoresearch(params)`
- `stream_command(command, args)` / `supported_commands()` / `supports_command(command)`
- `get_goal()` / `create_goal(params)` / `update_goal(params)` / `queue_goal(params)`
- `start_queued_goal()` / `list_goal_templates()` / `clear_goal()`
- `get_skills_registry(params)` / `install_skill(params)`
- `list_mcp_servers()` / `list_mcp_tools(params)` / `get_mcp_server_configs()`
- `get_state_info()` / `get_context_usage()` / `set_browser_capabilities(params)`
- `get_swarm_status()` / `start_swarm(params)` / `swarm_action(params)` /
  `post_swarm_message(params)` / `get_swarm_diff(params)` /
  `merge_swarm_worker(params)` / `shutdown_swarm()`
- `get_dream_status()` / `run_dream_now()` / `review_dream(params)` /
  `keep_dream_insight(id)` / `dismiss_dream_insight(id)` / `prune_dreams()` /
  `configure_dream(params)`

`start_automode(params)` rejects a whitespace-only `prompt` with
`Error::InvalidInput` before accessing the CLI transport. See the compile-checked
`sdk-control-features` example for all ten conversation, browser handoff, and
auto-mode control calls; live execution requires
`AUTOHAND_SDK_RUN_CONTROL_DEMO=1`.

### Skill Registry And MCP Discovery

```rust
use autohand_sdk::{
    GetSkillsRegistryParams, InstallSkillParams, McpListToolsParams,
    SkillInstallScope,
};

let registry = sdk
    .get_skills_registry(GetSkillsRegistryParams {
        force_refresh: Some(true),
    })
    .await?;
let installed = sdk
    .install_skill(InstallSkillParams {
        skill_name: "code-review".into(),
        scope: SkillInstallScope::Project,
        force: None,
    })
    .await?;
let servers = sdk.list_mcp_servers().await?;
let tools = sdk
    .list_mcp_tools(McpListToolsParams {
        server_name: Some("github".into()),
    })
    .await?;
let configs = sdk.get_mcp_server_configs().await?;
```

The MCP configuration transport is the closed `McpTransport::{Stdio, Sse,
Http}` enum. Optional registry metadata and server configuration fields remain
optional during deserialization.

## `Agent`

High-level API for application code.

```rust
let mut agent = Agent::create(Config::from_env().with_cwd(".")).await?;
let mut run = agent.send("Review the public API.").await?;
let result = run.wait().await?;
agent.close().await?;
```

Methods:

- `Agent::create(config)`
- `Agent::from_sdk(sdk)`
- `send(prompt)`
- `run(prompt)`
- `run_json<T>(prompt, options)`
- `runtime_facts()`
- `run_answer<T>(envelope, schema, limits)`
- `allow_permission(request_id)`
- `deny_permission(request_id)`
- `set_plan_mode(enabled)`
- `reset()`
- `create_browser_handoff(params)`
- `attach_browser_handoff(params)`
- `attach_latest_browser_handoff()`
- `start_automode(params)`
- `get_automode_status()`
- `pause_automode()`
- `resume_automode()`
- `cancel_automode(params)`
- `get_automode_log(params)`
- `close()`
- `autoresearch(objective)`
- `command(command, args)` / `deep_research(objective)`
- `get_state_info()` / `get_context_usage()` / `set_browser_capabilities(params)`
- All typed persistent-goal methods exposed by `AutohandSdk`
- All typed autoresearch lifecycle and ledger methods exposed by `AutohandSdk`
- All typed skill registry and MCP discovery methods exposed by `AutohandSdk`
- All typed Swarm (`get_swarm_status`, `start_swarm`, `swarm_action`, `post_swarm_message`, `get_swarm_diff`, `merge_swarm_worker`, `shutdown_swarm`) and Dream (`get_dream_status`, `run_dream_now`, `review_dream`, `keep_dream_insight`, `dismiss_dream_insight`, `prune_dreams`, `configure_dream`) methods exposed by `AutohandSdk`

## `Run`

Represents a single agent run.

- `next()`: receive the next event.
- `wait()`: wait until the run finishes and collect text/events.
- `json<T>()`: parse final output as JSON.
- `abort()`: interrupt the current run.

`RunResult::status` is the closed `RunStatus::{Completed, Failed, Cancelled}`
enum. An error terminal event is never reported as completed. `Run::abort`,
an active `Run` dropped by its consumer, transport timeout, and SDK shutdown
terminate the CLI process tree.

## `SdkEvent`

Typed event envelope with raw JSON access.

Helpers:

- `text_delta()`
- `message_content()`
- `tool_name()`
- `request_id()`
- `description()`

Event types include:

- `agent_start`
- `turn_start`
- `message_update`
- `message_end`
- `tool_start`
- `tool_update`
- `tool_end`
- `permission_request`
- `error`
- `autoresearch` (decode with `SdkEvent::autoresearch()`)

## Replayable Autoresearch

`AutoresearchStartParams` configures the objective, primary and secondary
metrics, constraints, adaptive sampling, file scope, subagents, and retention.
Both `Agent` and `AutohandSdk` expose typed methods for start/status/stop,
history, replay, rescore, compare, Pareto, pin, and prune.

`AutoresearchRescoreParams::attempt(id)` and
`AutoresearchRescoreParams::all()` make mutually exclusive selections explicit.
`SdkEvent::autoresearch()` decodes lifecycle and ledger-operation notifications.
`AutoresearchHookEvent` provides the canonical CLI hook names.

See [Replayable Autoresearch](./autoresearch.md) for complete examples and
retention safety guidance.

## Structured JSON

```rust
#[derive(serde::Deserialize)]
struct ReleaseRisk {
    summary: String,
}

let risk: ReleaseRisk = agent
    .run_json("Assess release readiness.", JsonRunOptions::default())
    .await?;
```

`run_json` remains for compatibility with interactive callers. It uses
prompt-level instructions and tolerant extraction, so it is not a strict
security seam. It returns `Error::RunTerminated` instead of decoding text from
a failed or cancelled run. Use `run_answer` for Blueprint.
