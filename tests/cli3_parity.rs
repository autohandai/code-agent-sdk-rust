#![cfg(unix)]

use std::{fs, os::unix::fs::PermissionsExt};

use autohand_sdk::{
    read_active_agents_at, read_active_agents_from, rpc_codes, ActiveAgentMode, Agent,
    AnswerOnlyProfile, AutohandSdk, BedrockApiMode, BedrockAuthMode, BrowserCapabilitiesParams,
    Config, DreamConfigParams, DreamFocus, DreamReviewParams, DreamState, Error,
    HookSubagentStopReason, ProgramStatusState, ProviderName, ReasoningEffort, SdkEvent,
    SwarmActionName, SwarmActionParams, SwarmDiffParams, SwarmMergeParams, SwarmPostParams,
    SwarmStartParams, SwarmWorkspaceMode, TurnOutcome, WorktreeMode, XaiAuthMode,
    ACTIVE_AGENT_STALE_THRESHOLD_MS, ENV_AUTOHAND_PROVIDER, ENV_AUTOHAND_RUN_SETTINGS,
};
use serde_json::json;
use tempfile::tempdir;

#[test]
fn cli3_providers_reasoning_effort_and_flags() {
    let built_in = ProviderName::all_built_in();
    assert_eq!(built_in.len(), 17);
    assert!(built_in.contains(&ProviderName::Anthropic));
    assert_eq!(ProviderName::Anthropic.as_str(), "anthropic");
    assert_eq!(ProviderName::BlueprintLocal.as_str(), "blueprint-local");

    let custom = ProviderName::custom_id("local-vllm");
    assert_eq!(custom.as_str(), "custom:local-vllm");
    assert!(custom.is_custom_scoped());
    assert!(!custom.is_extension_scoped());

    let ext = ProviderName::extension_id("acme-router");
    assert_eq!(ext.as_str(), "extension:acme-router");
    assert!(ext.is_extension_scoped());
    assert!(!ext.is_custom_scoped());

    assert_eq!(
        "anthropic".parse::<ProviderName>().unwrap(),
        ProviderName::Anthropic
    );
    assert_eq!(
        "extension:acme".parse::<ProviderName>().unwrap(),
        ProviderName::Extension("extension:acme".into())
    );
    assert_eq!(ReasoningEffort::None.as_str(), "none");
    assert_eq!(ReasoningEffort::Xhigh.as_str(), "xhigh");
    assert_eq!(ReasoningEffort::Max.as_str(), "max");
    assert_eq!(rpc_codes::AUTHENTICATION_REQUIRED, -32011);
    assert_eq!(rpc_codes::OUTPUT_INVALID, -32016);

    let config = Config {
        auto_commit: true,
        no_daemon: true,
        offline: true,
        ephemeral: true,
        worktree: Some(WorktreeMode::Named("feat-x".into())),
        client_context: Some("vscode".into()),
        restricted: true,
        plan: true,
        allowed_tools: vec!["read_file".into(), "run_command(git:*)".into()],
        disallowed_tools: vec!["delete_path".into()],
        max_requests: Some(20),
        max_duration_seconds: Some(180),
        search_engine: Some("exa".into()),
        profile: Some("ci".into()),
        config_overrides: vec!["ui.theme=minimal".into()],
        dream: Some(true),
        browser: Some(false),
        sdk_session_reference: Some("ref-123".into()),
        sdk_resume_last: true,
        run_settings: Some(json!({"features": {"usageV2": true}})),
        provider: Some(ProviderName::Anthropic),
        reasoning_effort: Some(ReasoningEffort::Xhigh),
        xai_auth_mode: Some(XaiAuthMode::Oauth),
        ..Default::default()
    };

    let args = config.cli_args();
    assert!(
        !args.iter().any(|arg| arg == "-c"),
        "auto_commit must emit --auto-commit instead of -c: {args:?}"
    );
    for expected in [
        "--auto-commit",
        "--no-daemon",
        "--offline",
        "--ephemeral",
        "--worktree",
        "feat-x",
        "--client-context",
        "vscode",
        "--restricted",
        "--plan",
        "--allowed-tools",
        "read_file,run_command(git:*)",
        "--disallowed-tools",
        "delete_path",
        "--max-requests",
        "20",
        "--max-duration",
        "180",
        "--search-engine",
        "exa",
        "--profile",
        "ci",
        "--set",
        "ui.theme=minimal",
        "--dream",
        "on",
        "--no-browser",
        "--sdk-session-reference",
        "ref-123",
        "--sdk-resume-last",
        "--sdk-settings-version",
        "1",
    ] {
        assert!(
            args.iter().any(|arg| arg == expected),
            "missing {expected} in {args:?}"
        );
    }

    let disabled = Config {
        worktree: Some(WorktreeMode::Disabled),
        dream: Some(false),
        browser: Some(true),
        ..Default::default()
    }
    .cli_args();
    assert!(disabled.iter().any(|a| a == "--no-worktree"));
    assert!(disabled.iter().any(|a| a == "--no-dream"));
    assert!(disabled.iter().any(|a| a == "--browser"));

    let env = config.cli_env();
    assert_eq!(
        env.get(ENV_AUTOHAND_PROVIDER).map(String::as_str),
        Some("anthropic")
    );
    let parsed_settings: serde_json::Value =
        serde_json::from_str(env.get(ENV_AUTOHAND_RUN_SETTINGS).unwrap()).unwrap();
    assert_eq!(parsed_settings["features"]["usageV2"], true);
    assert_eq!(parsed_settings["anthropic"]["reasoningEffort"], "xhigh");

    // Automatic AUTOHAND_RUN_SETTINGS + --sdk-settings-version 1 synthesis without manual run_settings
    let xai_cfg = Config {
        provider: Some(ProviderName::Xai),
        xai_auth_mode: Some(XaiAuthMode::Oauth),
        reasoning_effort: Some(ReasoningEffort::High),
        client_context: Some("chrome".into()),
        ..Default::default()
    };
    let xai_args = xai_cfg.cli_args();
    assert!(xai_args
        .windows(2)
        .any(|w| w == ["--sdk-settings-version", "1"]));
    assert!(xai_args
        .windows(2)
        .any(|w| w == ["--client-context", "browser"]));
    let xai_settings: serde_json::Value =
        serde_json::from_str(xai_cfg.cli_env().get(ENV_AUTOHAND_RUN_SETTINGS).unwrap()).unwrap();
    assert_eq!(xai_settings["xai"]["authMode"], "oauth");
    assert_eq!(xai_settings["xai"]["reasoningEffort"], "high");

    let bedrock_cfg = Config {
        provider: Some(ProviderName::Bedrock),
        bedrock_api_mode: Some(BedrockApiMode::Converse),
        bedrock_auth_mode: Some(BedrockAuthMode::AwsCredentials),
        ..Default::default()
    };
    let bedrock_settings: serde_json::Value = serde_json::from_str(
        bedrock_cfg
            .cli_env()
            .get(ENV_AUTOHAND_RUN_SETTINGS)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(bedrock_settings["bedrock"]["apiMode"], "converse");
    assert_eq!(bedrock_settings["bedrock"]["authMode"], "aws-credentials");

    let custom_cfg = Config {
        provider: Some(ProviderName::custom_id("acme")),
        api_key: Some("sk-custom".into()),
        ..Default::default()
    };
    let custom_settings: serde_json::Value =
        serde_json::from_str(custom_cfg.cli_env().get(ENV_AUTOHAND_RUN_SETTINGS).unwrap()).unwrap();
    assert_eq!(
        custom_settings["customProviders"]["acme"]["apiKey"],
        "sk-custom"
    );

    let ext_cfg = Config {
        provider: Some(ProviderName::extension_id("trusted")),
        api_key: Some("sk-ext".into()),
        ..Default::default()
    };
    let ext_settings: serde_json::Value =
        serde_json::from_str(ext_cfg.cli_env().get(ENV_AUTOHAND_RUN_SETTINGS).unwrap()).unwrap();
    assert_eq!(
        ext_settings["extensionProviders"]["extension:trusted"]["apiKey"],
        "sk-ext"
    );

    // Restricted Blueprint profile must reject interactive CLI-3 flags
    let mut restricted_cfg =
        Config::default().with_answer_only_profile(AnswerOnlyProfile::blueprint());
    restricted_cfg.offline = true;
    let mut sdk = AutohandSdk::new(restricted_cfg);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    assert!(matches!(
        rt.block_on(sdk.start()),
        Err(Error::InvalidInput(_))
    ));
}

#[tokio::test]
async fn routes_swarm_dream_browser_and_state_rpcs() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("fake-autohand");
    fs::write(
        &cli,
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *autohand.getState*)
      res='{"status":"idle","sessionId":"s1","model":"fantail","workspace":"/w","contextPercent":12.5,"messageCount":3,"authenticatedUser":{"id":"u1","email":"dev@autohand.ai","name":"Dev"}}' ;;
    *autohand.getContextUsage*)
      res='{"systemPrompt":100,"tools":200,"messages":300,"mcpTools":50,"memoryFiles":25,"total":675,"contextWindow":200000,"usagePercent":0.3375,"isWarning":false,"isCritical":false}' ;;
    *autohand.swarm.status*|*autohand.swarm.start*)
      res='{"active":true,"id":"sw-1","title":"Audit","coordinatorProvider":"autohandai","coordinatorModel":"fantail","members":[{"name":"worker-1","addedBy":"coordinator","provider":"autohandai","model":"fantail","state":"working","workspaceMode":"share","workspacePath":"/w","runId":"r1","turnsCompleted":2,"tokensUsed":500,"costUsd":0.02,"pendingMentions":0,"liveEvents":[],"createdAt":"now","updatedAt":"now"}],"board":[],"totalTokensUsed":500,"totalCostUsd":0.02,"updatedAt":1700000000}' ;;
    *autohand.swarm.action*)
      res='{"ok":true,"action":"add","summary":"Added worker-2","data":{"name":"worker-2"}}' ;;
    *autohand.swarm.post*)
      res='{"id":"p1","seq":1,"author":"host","mentions":["worker-1"],"body":"@worker-1 check","timestamp":"now","kind":"post"}' ;;
    *autohand.swarm.diff*)
      res='[{"worker":"worker-1","workspaceMode":"share","workspacePath":"/w","stat":"1 file","diff":"+ok","hasChanges":true}]' ;;
    *autohand.swarm.merge*)
      res='{"ok":true,"worker":"worker-1","merged":true,"backend":"worktree","changeId":null,"summary":"Merged cleanly"}' ;;
    *autohand.swarm.shutdown*)
      res='{"success":true}' ;;
    *autohand.dream.status*|*autohand.dream.config*)
      res='{"state":"armed","enabled":true,"idleTimeoutMs":300000,"isDreaming":false,"lastActivityAt":1700000000,"totalSavedInSession":1,"dreamsToday":2,"maxDreamsPerDay":10,"unreviewedCount":1,"activeLenses":["change","health"]}' ;;
    *autohand.dream.now*)
      res='{"summary":{"startedAt":"t0","finishedAt":"t1","interrupted":false,"savedCount":1,"savedIds":["d1"],"focus":"last-change"},"snapshot":{"state":"cooldown","enabled":true,"idleTimeoutMs":300000,"isDreaming":false,"lastActivityAt":1700000001,"totalSavedInSession":1,"dreamsToday":2,"maxDreamsPerDay":10,"unreviewedCount":1,"activeLenses":["change"]}}' ;;
    *autohand.dream.review*)
      res='{"entries":[{"id":"d1","content":"Reuse line_buf","tags":["perf"],"anchors":[{"file":"transport.rs","line":10}],"confidence":"high","stale":false,"createdAt":"t0","updatedAt":"t1"}],"snapshot":{"state":"armed","enabled":true,"idleTimeoutMs":300000,"isDreaming":false,"lastActivityAt":1700000001,"totalSavedInSession":1,"dreamsToday":2,"maxDreamsPerDay":10,"unreviewedCount":1,"activeLenses":["health"]}}' ;;
    *autohand.dream.keep*|*autohand.dream.dismiss*)
      res='{"success":true,"id":"d1","snapshot":{"state":"armed","enabled":true,"idleTimeoutMs":300000,"isDreaming":false,"lastActivityAt":1700000001,"totalSavedInSession":1,"dreamsToday":2,"maxDreamsPerDay":10,"unreviewedCount":0,"activeLenses":["health"]}}' ;;
    *autohand.dream.prune*)
      res='{"expiredCount":1,"expiredIds":["d0"],"snapshot":{"state":"armed","enabled":true,"idleTimeoutMs":300000,"isDreaming":false,"lastActivityAt":1700000001,"totalSavedInSession":1,"dreamsToday":2,"maxDreamsPerDay":10,"unreviewedCount":0,"activeLenses":["health"]}}' ;;
    *autohand.browserCapabilities.set*)
      res='{"enabled":true,"protocolVersion":2,"tools":["navigate","screenshot"]}' ;;
    *)
      res='{"success":true}' ;;
  esac
  printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$id" "$res"
done
"#,
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();

    let mut agent = Agent::create(Config::default().with_cli_path(&cli))
        .await
        .unwrap();

    let state = agent.get_state_info().await.unwrap();
    assert_eq!(
        state.authenticated_user.as_ref().map(|u| u.email.as_str()),
        Some("dev@autohand.ai")
    );
    let usage = agent.get_context_usage().await.unwrap();
    assert_eq!(usage.context_window, Some(200_000));
    assert_eq!(usage.is_critical, Some(false));

    let swarm = agent.get_swarm_status().await.unwrap();
    assert!(swarm.active);
    assert_eq!(swarm.members.len(), 1);
    let started = agent
        .start_swarm(SwarmStartParams {
            title: Some("Audit".into()),
            goal: Some("Verify".into()),
        })
        .await
        .unwrap();
    assert_eq!(started.id, "sw-1");

    let mut add_action = SwarmActionParams::new(SwarmActionName::Add);
    add_action.name = Some("worker-2".into());
    add_action.workspace = Some(SwarmWorkspaceMode::Share);
    assert!(agent.swarm_action(add_action).await.unwrap().ok);

    assert!(matches!(
        agent.post_swarm_message(SwarmPostParams::new("   ")).await,
        Err(Error::InvalidInput(_))
    ));
    let post = agent
        .post_swarm_message(SwarmPostParams::new("@worker-1 check"))
        .await
        .unwrap();
    assert_eq!(post.seq, 1);

    let diffs = agent
        .get_swarm_diff(SwarmDiffParams {
            name: Some("worker-1".into()),
        })
        .await
        .unwrap();
    assert_eq!(diffs.len(), 1);
    assert!(diffs[0].has_changes);

    assert!(matches!(
        agent.merge_swarm_worker(SwarmMergeParams::new(" ")).await,
        Err(Error::InvalidInput(_))
    ));
    assert!(
        agent
            .merge_swarm_worker(SwarmMergeParams::new("worker-1"))
            .await
            .unwrap()
            .merged
    );
    assert!(agent.shutdown_swarm().await.unwrap().success);

    let dream = agent.get_dream_status().await.unwrap();
    assert_eq!(dream.state, DreamState::Armed);
    let dream_now = agent.run_dream_now().await.unwrap();
    assert_eq!(
        dream_now.summary.as_ref().map(|s| s.focus),
        Some(DreamFocus::LastChange)
    );
    let review = agent
        .review_dream(DreamReviewParams::default())
        .await
        .unwrap();
    assert_eq!(review.entries.len(), 1);
    assert!(matches!(
        agent.keep_dream_insight(" ").await,
        Err(Error::InvalidInput(_))
    ));
    assert!(agent.keep_dream_insight("d1").await.unwrap().success);
    assert!(agent.dismiss_dream_insight("d1").await.unwrap().success);
    assert_eq!(agent.prune_dreams().await.unwrap().expired_count, 1);
    assert!(
        agent
            .configure_dream(DreamConfigParams {
                enabled: Some(true),
                idle_timeout_minutes: Some(10),
            })
            .await
            .unwrap()
            .enabled
    );

    let caps = agent
        .set_browser_capabilities(BrowserCapabilitiesParams {
            protocol_version: 2,
            extension_version: "1.4.0".into(),
            tools: vec!["navigate".into(), "screenshot".into()],
        })
        .await
        .unwrap();
    assert!(caps.enabled);
    assert_eq!(caps.protocol_version, 2);

    agent.close().await.unwrap();
}

#[tokio::test]
async fn streams_cli3_notifications_hooks_and_optional_fields() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("fake-autohand");
    fs::write(
        &cli,
        r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *autohand.prompt*)
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.updateAvailable","params":{"currentVersion":"0.9.12","latestVersion":"0.9.15","channel":"stable","updateCommand":"autohand update"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.swarmUpdate","params":{"snapshot":{"active":true,"id":"sw-1","title":"T","coordinatorProvider":"autohandai","coordinatorModel":"fantail","members":[],"board":[],"totalTokensUsed":0,"totalCostUsd":0,"updatedAt":1},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.dreamUpdate","params":{"snapshot":{"state":"reflecting","enabled":true,"idleTimeoutMs":60000,"isDreaming":true,"lastActivityAt":1,"totalSavedInSession":0,"dreamsToday":0,"maxDreamsPerDay":5,"unreviewedCount":0,"activeLenses":["change"]},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.schedule.triggered","params":{"prompt":"check build","scheduleId":"sched-1","timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.skillAttachment","params":{"receipt":{"skill":"rust"},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.peerUpdate","params":{"event":{"kind":"joined"},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.resourceUpdate","params":{"event":{"kind":"claim"},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.ping","params":{"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.programStatus","params":{"state":"blocked","kind":"permission","progress":0.5,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.subagentStart","params":{"subagentId":"sub-1","subagentName":"verifier","subagentType":"worker","timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.computerUseStop","params":{"runId":"cu-1","status":"done","duration":12.5,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.reviewCompleted","params":{"event":"review:completed","success":true,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.rateLimit","params":{"error":"429 Too Many Requests","retryAfterMs":1500,"httpStatus":429,"provider":"anthropic","timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.agentStart","params":{"sessionId":"s1","model":"fantail","workspace":"/w","contextPercent":4.5,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.toolStart","params":{"toolId":"t2","parentToolId":"t1","toolName":"read_file","args":{},"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.toolEnd","params":{"toolId":"t2","parentToolId":"t1","toolName":"read_file","success":false,"interrupted":true,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.messageEnd","params":{"messageId":"m1","content":"partial","aborted":true,"timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.stop","params":{"tokensUsed":10,"toolCallsCount":1,"duration":5,"outcome":"needs_review","timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.hook.subagentStop","params":{"subagentId":"sub-1","subagentName":"verifier","subagentType":"worker","success":false,"duration":12,"status":"stopped","reason":"iteration_limit","timestamp":"now"}}'
      printf '%s\n' '{"jsonrpc":"2.0","method":"autohand.turnEnd","params":{"turnId":"t1","reason":"completed","timestamp":"now"}}'
      printf '{"jsonrpc":"2.0","id":%s,"result":{"ok":true}}\n' "$id"
      ;;
    *)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"ready":true}}\n' "$id"
      ;;
  esac
done
"#,
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();

    let mut sdk = AutohandSdk::new(Config::default().with_cli_path(&cli));
    sdk.start().await.unwrap();
    let mut stream = sdk.stream_prompt("emit", Default::default()).await.unwrap();
    let mut events = Vec::new();
    while let Some(ev) = stream.recv().await {
        events.push(ev.unwrap());
    }
    sdk.stop().await.unwrap();

    assert_eq!(
        events[0]
            .update_available()
            .unwrap()
            .unwrap()
            .latest_version,
        "0.9.15"
    );
    assert_eq!(
        events[1].swarm_update().unwrap().unwrap().snapshot.id,
        "sw-1"
    );
    assert_eq!(
        events[2].dream_update().unwrap().unwrap().snapshot.state,
        DreamState::Reflecting
    );
    assert_eq!(
        events[3]
            .schedule_triggered()
            .unwrap()
            .unwrap()
            .schedule_id
            .as_deref(),
        Some("sched-1")
    );
    assert_eq!(
        events[4].skill_attachment().unwrap().unwrap().receipt["skill"],
        "rust"
    );
    assert_eq!(
        events[5].peer_update().unwrap().unwrap().event["kind"],
        "joined"
    );
    assert_eq!(
        events[6].resource_update().unwrap().unwrap().event["kind"],
        "claim"
    );
    assert_eq!(
        events[7].ping().unwrap().unwrap().timestamp.as_deref(),
        Some("now")
    );

    assert_eq!(
        events[8].notification_method(),
        Some("autohand.hook.programStatus")
    );
    assert_eq!(
        events[8].hook_program_status().unwrap().unwrap().state,
        ProgramStatusState::Blocked
    );
    assert_eq!(
        events[9]
            .hook_subagent_start()
            .unwrap()
            .unwrap()
            .subagent_id,
        "sub-1"
    );
    assert_eq!(
        events[10].hook_computer_use_stop().unwrap().unwrap().run_id,
        "cu-1"
    );
    assert_eq!(
        events[11].hook_review_completed().unwrap().unwrap().event,
        "review:completed"
    );
    assert_eq!(
        events[12].hook_rate_limit().unwrap().unwrap().http_status,
        Some(429)
    );
    assert_eq!(events[13].context_percent(), Some(4.5));
    assert_eq!(events[14].parent_tool_id(), Some("t1"));
    assert_eq!(events[15].tool_interrupted(), Some(true));
    assert_eq!(events[16].message_aborted(), Some(true));
    assert_eq!(
        events[17].hook_stop().unwrap().unwrap().outcome,
        Some(TurnOutcome::NeedsReview)
    );
    let sub_stop = events[18].hook_subagent_stop().unwrap().unwrap();
    assert_eq!(sub_stop.status.as_deref(), Some("stopped"));
    assert_eq!(
        sub_stop.reason,
        Some(HookSubagentStopReason::IterationLimit)
    );
}

#[test]
fn reads_active_agent_registry_records_with_cli3_fields() {
    let dir = tempdir().unwrap();
    let payload = json!({
        "version": 1,
        "pid": 9001,
        "sessionId": "sess-1",
        "workspaceRoot": "/workspace",
        "projectName": "sdk",
        "provider": "anthropic",
        "model": "claude-sonnet-4-5",
        "mode": "teammate",
        "status": "working",
        "startedAt": "2026-12-20T00:00:00Z",
        "updatedAt": "2026-12-20T00:00:05Z",
        "messageCount": 3,
        "contextPercent": 14.2,
        "tokensUsed": 1024,
        "tokensUsageStatus": "actual",
        "sessionTokensUsed": 4096,
        "activity": {
            "claims": ["rust/src/transport.rs"],
            "headRef": {"branch": "main", "sha": "deadbeef"}
        },
        "communication": {"transport": "uds"}
    });
    fs::write(
        dir.path().join("sess-1.inst-1.json"),
        serde_json::to_vec(&payload).unwrap(),
    )
    .unwrap();

    let mut stale_payload = payload.clone();
    stale_payload["sessionId"] = json!("sess-stale");
    stale_payload["updatedAt"] = json!("2026-12-20T00:00:04.999Z");
    fs::write(
        dir.path().join("sess-stale.json"),
        serde_json::to_vec(&stale_payload).unwrap(),
    )
    .unwrap();

    let mut offset_fresh_payload = payload.clone();
    offset_fresh_payload["sessionId"] = json!("sess-offset");
    offset_fresh_payload["updatedAt"] = json!("2026-12-20T02:00:05.250+02:00");
    fs::write(
        dir.path().join("sess-offset.json"),
        serde_json::to_vec(&offset_fresh_payload).unwrap(),
    )
    .unwrap();

    let all_records = read_active_agents_from(dir.path()).unwrap();
    assert_eq!(all_records.len(), 3);

    // Reference timestamp: 2026-12-20T00:00:20.000Z (1_797_724_820_000 ms).
    // `sess-1` (00:00:05.000Z -> age 15_000 ms == ACTIVE_AGENT_STALE_THRESHOLD_MS) is fresh,
    // `sess-offset` (00:00:05.250Z -> age 14_750 ms) is fresh,
    // `sess-stale` (00:00:04.999Z -> age 15_001 ms > ACTIVE_AGENT_STALE_THRESHOLD_MS) is filtered out.
    let now_unix_ms = all_records
        .iter()
        .find(|r| r.session_id == "sess-1")
        .unwrap()
        .updated_at_unix_ms()
        .unwrap()
        + ACTIVE_AGENT_STALE_THRESHOLD_MS;
    assert_eq!(now_unix_ms, 1_797_724_820_000);

    let mut fresh_records = read_active_agents_at(dir.path(), now_unix_ms).unwrap();
    fresh_records.sort_by(|a, b| a.session_id.cmp(&b.session_id));
    assert_eq!(fresh_records.len(), 2);
    assert_eq!(fresh_records[0].session_id, "sess-1");
    assert_eq!(fresh_records[0].mode, ActiveAgentMode::Teammate);
    assert_eq!(fresh_records[0].session_tokens_used, Some(4096));
    assert_eq!(
        fresh_records[0]
            .activity
            .as_ref()
            .map(|a| a.claims.as_slice()),
        Some(&["rust/src/transport.rs".to_string()][..])
    );
    assert_eq!(
        fresh_records[0]
            .communication
            .as_ref()
            .and_then(|c| c.get("transport"))
            .and_then(|v| v.as_str()),
        Some("uds")
    );
    assert_eq!(fresh_records[1].session_id, "sess-offset");
    assert!(!fresh_records[0].is_stale_at(now_unix_ms));
    assert!(fresh_records[0].is_stale_at(now_unix_ms + 1));
}

#[tokio::test]
async fn fast_exit_null_id_startup_error_surfaces_across_tight_iterations() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join("fake-autohand");
    fs::write(
        &cli,
        r#"#!/bin/sh
printf '%s\n' '{"jsonrpc":"2.0","id":null,"error":{"code":-32011,"message":"sign in required","data":{"kind":"authentication_required","retryable":true,"providerId":"autohandai"}}}'
exit 1
"#,
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();

    for iter in 0..10 {
        let result = Agent::create(Config::default().with_cli_path(&cli)).await;
        assert!(
            matches!(
                result,
                Err(Error::AuthenticationRequired {
                    code: -32011,
                    retryable: true,
                    ..
                })
            ),
            "iter {iter} returned {:?}",
            result.as_ref().err()
        );
    }
}

#[test]
fn rejects_malformed_cli3_notification_enums_and_null_receipts() {
    assert!(SdkEvent::new(
        "hook_program_status",
        json!({"state": "bogus", "timestamp": "now"})
    )
    .hook_program_status()
    .unwrap()
    .is_err());
    assert!(SdkEvent::new(
        "hook_program_status",
        json!({"state": "blocked", "kind": "bogus", "timestamp": "now"})
    )
    .hook_program_status()
    .unwrap()
    .is_err());
    assert!(SdkEvent::new(
        "hook_computer_use_start",
        json!({"runId": "cu-1", "status": "bogus", "timestamp": "now"})
    )
    .hook_computer_use_start()
    .unwrap()
    .is_err());
    assert!(SdkEvent::new(
        "hook_review_start",
        json!({"event": "review:end", "timestamp": "now"})
    )
    .hook_review_start()
    .unwrap()
    .is_err());
    assert!(SdkEvent::new(
        "skill_attachment",
        json!({"receipt": null, "timestamp": "now"})
    )
    .skill_attachment()
    .unwrap()
    .is_err());
}
