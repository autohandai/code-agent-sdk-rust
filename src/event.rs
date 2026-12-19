use std::borrow::Cow;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TurnEndUsage {
    pub tokens_used: Option<u64>,
    pub tokens_usage_status: Option<TokenUsageStatus>,
    pub duration_ms: Option<u64>,
    pub context_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TokenUsageStatus {
    Actual,
    Unavailable,
}

use crate::{AutoresearchEvent, AutoresearchLifecycleEvent, AutoresearchOperationEvent};

#[derive(Debug, Clone, PartialEq)]
pub struct SdkEvent {
    pub event_type: String,
    pub raw: Value,
}

fn decode_borrowed<T: DeserializeOwned>(value: &Value) -> serde_json::Result<T> {
    T::deserialize(value)
}

fn decode_review_event(
    value: &Value,
    expected: &str,
) -> serde_json::Result<crate::HookReviewEvent> {
    let decoded = decode_borrowed::<crate::HookReviewEvent>(value)?;
    if decoded.event == expected {
        Ok(decoded)
    } else {
        Err(serde::de::Error::custom(format!(
            "expected review event {expected}, got {}",
            decoded.event
        )))
    }
}

impl SdkEvent {
    pub fn new(event_type: impl Into<String>, raw: Value) -> Self {
        Self {
            event_type: event_type.into(),
            raw,
        }
    }

    /// Returns the exact JSON-RPC method for a first-class hook notification.
    pub fn notification_method(&self) -> Option<&str> {
        hook_type_to_method(&self.event_type)
    }

    pub fn text_delta(&self) -> Option<&str> {
        self.raw.get("delta").and_then(Value::as_str)
    }

    pub fn message_content(&self) -> Option<&str> {
        self.raw.get("content").and_then(Value::as_str)
    }

    pub fn message_aborted(&self) -> Option<bool> {
        self.raw.get("aborted").and_then(Value::as_bool)
    }

    pub fn context_percent(&self) -> Option<f64> {
        self.raw.get("contextPercent").and_then(Value::as_f64)
    }

    pub fn tool_name(&self) -> Option<&str> {
        self.raw
            .get("toolName")
            .or_else(|| self.raw.get("tool_name"))
            .and_then(Value::as_str)
    }

    pub fn parent_tool_id(&self) -> Option<&str> {
        self.raw.get("parentToolId").and_then(Value::as_str)
    }

    pub fn tool_interrupted(&self) -> Option<bool> {
        self.raw.get("interrupted").and_then(Value::as_bool)
    }

    pub fn error_type(&self) -> Option<&str> {
        self.raw.get("errorType").and_then(Value::as_str)
    }

    pub fn request_id(&self) -> Option<&str> {
        self.raw
            .get("requestId")
            .or_else(|| self.raw.get("request_id"))
            .and_then(Value::as_str)
    }

    pub fn description(&self) -> Option<&str> {
        self.raw.get("description").and_then(Value::as_str)
    }

    /// Decodes a typed autoresearch lifecycle or ledger-operation event without cloning `raw`.
    pub fn autoresearch(&self) -> Option<serde_json::Result<AutoresearchEvent>> {
        if self.event_type != "autoresearch" {
            return None;
        }
        if self.raw.get("operation").is_some() {
            return Some(
                decode_borrowed::<AutoresearchOperationEvent>(&self.raw)
                    .map(AutoresearchEvent::Operation),
            );
        }
        Some(
            decode_borrowed::<AutoresearchLifecycleEvent>(&self.raw)
                .map(AutoresearchEvent::Lifecycle),
        )
    }

    pub fn turn_end_usage(&self) -> Option<serde_json::Result<TurnEndUsage>> {
        (self.event_type == "turn_end").then(|| decode_borrowed(&self.raw))
    }

    /// Decode a completed tool step while retaining the original event payload.
    pub fn step_end(&self) -> Option<serde_json::Result<crate::StepEndEvent>> {
        (self.event_type == "step_end").then(|| decode_borrowed(&self.raw))
    }

    /// Decodes an auto-mode iteration while retaining `raw` for forward compatibility.
    pub fn automode_iteration(&self) -> Option<serde_json::Result<crate::AutomodeIterationEvent>> {
        (self.event_type == "automode_iteration").then(|| decode_borrowed(&self.raw))
    }

    pub fn automode_complete(&self) -> Option<serde_json::Result<crate::AutomodeCompleteEvent>> {
        (self.event_type == "automode_complete").then(|| decode_borrowed(&self.raw))
    }

    pub fn automode_error(&self) -> Option<serde_json::Result<crate::AutomodeErrorEvent>> {
        (self.event_type == "automode_error").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_pre_tool(&self) -> Option<serde_json::Result<crate::HookPreToolEvent>> {
        (self.event_type == "hook_pre_tool").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_post_tool(&self) -> Option<serde_json::Result<crate::HookPostToolEvent>> {
        (self.event_type == "hook_post_tool").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_pre_prompt(&self) -> Option<serde_json::Result<crate::HookPrePromptEvent>> {
        (self.event_type == "hook_pre_prompt").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_post_response(&self) -> Option<serde_json::Result<crate::HookPostResponseEvent>> {
        (self.event_type == "hook_post_response").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_file_modified(&self) -> Option<serde_json::Result<crate::HookFileModifiedEvent>> {
        (self.event_type == "file_modified").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_session_error(&self) -> Option<serde_json::Result<crate::HookSessionErrorEvent>> {
        (self.event_type == "hook_session_error").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_stop(&self) -> Option<serde_json::Result<crate::HookStopEvent>> {
        (self.event_type == "hook_stop").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_session_start(&self) -> Option<serde_json::Result<crate::HookSessionStartEvent>> {
        (self.event_type == "hook_session_start").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_session_end(&self) -> Option<serde_json::Result<crate::HookSessionEndEvent>> {
        (self.event_type == "hook_session_end").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_subagent_stop(&self) -> Option<serde_json::Result<crate::HookSubagentStopEvent>> {
        (self.event_type == "hook_subagent_stop").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_subagent_start(&self) -> Option<serde_json::Result<crate::HookSubagentStartEvent>> {
        (self.event_type == "hook_subagent_start").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_subagent_progress(
        &self,
    ) -> Option<serde_json::Result<crate::HookSubagentProgressEvent>> {
        (self.event_type == "hook_subagent_progress").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_subagent_message(
        &self,
    ) -> Option<serde_json::Result<crate::HookSubagentMessageEvent>> {
        (self.event_type == "hook_subagent_message").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_subagent_cancel_requested(
        &self,
    ) -> Option<serde_json::Result<crate::HookSubagentCancelRequestedEvent>> {
        (self.event_type == "hook_subagent_cancel_requested").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_program_status(&self) -> Option<serde_json::Result<crate::HookProgramStatusEvent>> {
        (self.event_type == "hook_program_status").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_computer_use_start(
        &self,
    ) -> Option<serde_json::Result<crate::HookComputerUseStartEvent>> {
        (self.event_type == "hook_computer_use_start").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_computer_use_progress(
        &self,
    ) -> Option<serde_json::Result<crate::HookComputerUseProgressEvent>> {
        (self.event_type == "hook_computer_use_progress").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_computer_use_error(
        &self,
    ) -> Option<serde_json::Result<crate::HookComputerUseErrorEvent>> {
        (self.event_type == "hook_computer_use_error").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_computer_use_stop(
        &self,
    ) -> Option<serde_json::Result<crate::HookComputerUseStopEvent>> {
        (self.event_type == "hook_computer_use_stop").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_review_start(&self) -> Option<serde_json::Result<crate::HookReviewStartEvent>> {
        (self.event_type == "hook_review_start")
            .then(|| decode_review_event(&self.raw, "review:start"))
    }

    pub fn hook_review_end(&self) -> Option<serde_json::Result<crate::HookReviewEndEvent>> {
        (self.event_type == "hook_review_end").then(|| decode_review_event(&self.raw, "review:end"))
    }

    pub fn hook_review_paused(&self) -> Option<serde_json::Result<crate::HookReviewPausedEvent>> {
        (self.event_type == "hook_review_paused")
            .then(|| decode_review_event(&self.raw, "review:paused"))
    }

    pub fn hook_review_failed(&self) -> Option<serde_json::Result<crate::HookReviewFailedEvent>> {
        (self.event_type == "hook_review_failed")
            .then(|| decode_review_event(&self.raw, "review:failed"))
    }

    pub fn hook_review_completed(
        &self,
    ) -> Option<serde_json::Result<crate::HookReviewCompletedEvent>> {
        (self.event_type == "hook_review_completed")
            .then(|| decode_review_event(&self.raw, "review:completed"))
    }

    pub fn hook_rate_limit(&self) -> Option<serde_json::Result<crate::HookRateLimitEvent>> {
        (self.event_type == "hook_rate_limit").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_permission_request(
        &self,
    ) -> Option<serde_json::Result<crate::HookPermissionRequestEvent>> {
        (self.event_type == "hook_permission_request").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_notification(&self) -> Option<serde_json::Result<crate::HookNotificationEvent>> {
        (self.event_type == "hook_notification").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_context_compacted(
        &self,
    ) -> Option<serde_json::Result<crate::HookContextCompactedEvent>> {
        (self.event_type == "hook_context_compacted").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_context_overflow(
        &self,
    ) -> Option<serde_json::Result<crate::HookContextOverflowEvent>> {
        (self.event_type == "hook_context_overflow").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_context_warning(
        &self,
    ) -> Option<serde_json::Result<crate::HookContextWarningEvent>> {
        (self.event_type == "hook_context_warning").then(|| decode_borrowed(&self.raw))
    }

    pub fn hook_context_critical(
        &self,
    ) -> Option<serde_json::Result<crate::HookContextCriticalEvent>> {
        (self.event_type == "hook_context_critical").then(|| decode_borrowed(&self.raw))
    }

    pub fn mcp_invocation_request(
        &self,
    ) -> Option<serde_json::Result<crate::McpInvocationRequestEvent>> {
        (self.event_type == "mcp_invoke_request").then(|| decode_borrowed(&self.raw))
    }

    pub fn mcp_tools_changed(&self) -> Option<serde_json::Result<crate::McpToolsChangedEvent>> {
        (self.event_type == "mcp_tools_changed").then(|| decode_borrowed(&self.raw))
    }

    pub fn learning_progress(&self) -> Option<serde_json::Result<crate::LearningProgressEvent>> {
        (self.event_type == "learn_progress").then(|| decode_borrowed(&self.raw))
    }

    pub fn update_available(&self) -> Option<serde_json::Result<crate::UpdateAvailableEvent>> {
        (self.event_type == "update_available").then(|| decode_borrowed(&self.raw))
    }

    pub fn swarm_update(&self) -> Option<serde_json::Result<crate::SwarmUpdateEvent>> {
        (self.event_type == "swarm_update").then(|| decode_borrowed(&self.raw))
    }

    pub fn dream_update(&self) -> Option<serde_json::Result<crate::DreamUpdateEvent>> {
        (self.event_type == "dream_update").then(|| decode_borrowed(&self.raw))
    }

    pub fn schedule_triggered(&self) -> Option<serde_json::Result<crate::ScheduleTriggeredEvent>> {
        (self.event_type == "schedule_triggered").then(|| decode_borrowed(&self.raw))
    }

    pub fn skill_attachment(&self) -> Option<serde_json::Result<crate::SkillAttachmentEvent>> {
        (self.event_type == "skill_attachment").then(|| decode_borrowed(&self.raw))
    }

    pub fn peer_update(&self) -> Option<serde_json::Result<crate::PeerUpdateEvent>> {
        (self.event_type == "peer_update").then(|| decode_borrowed(&self.raw))
    }

    pub fn resource_update(&self) -> Option<serde_json::Result<crate::ResourceUpdateEvent>> {
        (self.event_type == "resource_update").then(|| decode_borrowed(&self.raw))
    }

    pub fn ping(&self) -> Option<serde_json::Result<crate::PingEvent>> {
        (self.event_type == "ping").then(|| decode_borrowed(&self.raw))
    }
}

pub(crate) fn event_from_notification(method: &str, mut params: Value) -> SdkEvent {
    if method.starts_with("autohand.autoresearch.") {
        if let Some(object) = params.as_object_mut() {
            match method {
                "autohand.autoresearch.start" => {
                    object.insert(
                        "type".to_string(),
                        Value::String("autoresearch".to_string()),
                    );
                    object.insert("phase".to_string(), Value::String("start".to_string()));
                }
                "autohand.autoresearch.status" => {
                    object.insert(
                        "type".to_string(),
                        Value::String("autoresearch".to_string()),
                    );
                    object.insert("phase".to_string(), Value::String("status".to_string()));
                }
                "autohand.autoresearch.pause" => {
                    object.insert(
                        "type".to_string(),
                        Value::String("autoresearch".to_string()),
                    );
                    object.insert("phase".to_string(), Value::String("pause".to_string()));
                }
                "autohand.autoresearch.event" => {
                    object.insert(
                        "type".to_string(),
                        Value::String("autoresearch".to_string()),
                    );
                }
                _ => {}
            }
        }
    }
    let event_type = if method.starts_with("autohand.hook.") {
        method_to_type(method).into_owned()
    } else {
        params
            .get("type")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| method_to_type(method).into_owned())
    };
    SdkEvent::new(event_type, params)
}

fn hook_type_to_method(event_type: &str) -> Option<&'static str> {
    match event_type {
        "hook_pre_tool" => Some("autohand.hook.preTool"),
        "hook_post_tool" => Some("autohand.hook.postTool"),
        "file_modified" => Some("autohand.hook.fileModified"),
        "hook_pre_prompt" => Some("autohand.hook.prePrompt"),
        "hook_post_response" => Some("autohand.hook.postResponse"),
        "hook_session_error" => Some("autohand.hook.sessionError"),
        "hook_stop" => Some("autohand.hook.stop"),
        "hook_session_start" => Some("autohand.hook.sessionStart"),
        "hook_session_end" => Some("autohand.hook.sessionEnd"),
        "hook_subagent_stop" => Some("autohand.hook.subagentStop"),
        "hook_subagent_start" => Some("autohand.hook.subagentStart"),
        "hook_subagent_progress" => Some("autohand.hook.subagentProgress"),
        "hook_subagent_message" => Some("autohand.hook.subagentMessage"),
        "hook_subagent_cancel_requested" => Some("autohand.hook.subagentCancelRequested"),
        "hook_program_status" => Some("autohand.hook.programStatus"),
        "hook_computer_use_start" => Some("autohand.hook.computerUseStart"),
        "hook_computer_use_progress" => Some("autohand.hook.computerUseProgress"),
        "hook_computer_use_error" => Some("autohand.hook.computerUseError"),
        "hook_computer_use_stop" => Some("autohand.hook.computerUseStop"),
        "hook_review_start" => Some("autohand.hook.reviewStart"),
        "hook_review_end" => Some("autohand.hook.reviewEnd"),
        "hook_review_paused" => Some("autohand.hook.reviewPaused"),
        "hook_review_failed" => Some("autohand.hook.reviewFailed"),
        "hook_review_completed" => Some("autohand.hook.reviewCompleted"),
        "hook_rate_limit" => Some("autohand.hook.rateLimit"),
        "hook_permission_request" => Some("autohand.hook.permissionRequest"),
        "hook_notification" => Some("autohand.hook.notification"),
        "hook_context_compacted" => Some("autohand.hook.contextCompacted"),
        "hook_context_overflow" => Some("autohand.hook.contextOverflow"),
        "hook_context_warning" => Some("autohand.hook.contextWarning"),
        "hook_context_critical" => Some("autohand.hook.contextCritical"),
        _ => None,
    }
}

fn method_to_type(method: &str) -> Cow<'static, str> {
    let known = match method {
        "autohand.agentStart" => "agent_start",
        "autohand.agentEnd" => "agent_end",
        "autohand.turnStart" => "turn_start",
        "autohand.turnEnd" => "turn_end",
        "autohand.stepEnd" => "step_end",
        "autohand.messageStart" => "message_start",
        "autohand.messageUpdate" => "message_update",
        "autohand.messageEnd" => "message_end",
        "autohand.toolStart" => "tool_start",
        "autohand.toolUpdate" => "tool_update",
        "autohand.toolEnd" => "tool_end",
        "autohand.permissionRequest" => "permission_request",
        "autohand.automode.iteration" => "automode_iteration",
        "autohand.automode.complete" => "automode_complete",
        "autohand.automode.error" => "automode_error",
        "autohand.hook.preTool" => "hook_pre_tool",
        "autohand.hook.postTool" => "hook_post_tool",
        "autohand.hook.fileModified" => "file_modified",
        "autohand.hook.prePrompt" => "hook_pre_prompt",
        "autohand.hook.postResponse" => "hook_post_response",
        "autohand.hook.sessionError" => "hook_session_error",
        "autohand.hook.stop" => "hook_stop",
        "autohand.hook.sessionStart" => "hook_session_start",
        "autohand.hook.sessionEnd" => "hook_session_end",
        "autohand.hook.subagentStop" => "hook_subagent_stop",
        "autohand.hook.subagentStart" => "hook_subagent_start",
        "autohand.hook.subagentProgress" => "hook_subagent_progress",
        "autohand.hook.subagentMessage" => "hook_subagent_message",
        "autohand.hook.subagentCancelRequested" => "hook_subagent_cancel_requested",
        "autohand.hook.programStatus" => "hook_program_status",
        "autohand.hook.computerUseStart" => "hook_computer_use_start",
        "autohand.hook.computerUseProgress" => "hook_computer_use_progress",
        "autohand.hook.computerUseError" => "hook_computer_use_error",
        "autohand.hook.computerUseStop" => "hook_computer_use_stop",
        "autohand.hook.reviewStart" => "hook_review_start",
        "autohand.hook.reviewEnd" => "hook_review_end",
        "autohand.hook.reviewPaused" => "hook_review_paused",
        "autohand.hook.reviewFailed" => "hook_review_failed",
        "autohand.hook.reviewCompleted" => "hook_review_completed",
        "autohand.hook.rateLimit" => "hook_rate_limit",
        "autohand.hook.permissionRequest" => "hook_permission_request",
        "autohand.hook.notification" => "hook_notification",
        "autohand.hook.contextCompacted" => "hook_context_compacted",
        "autohand.hook.contextOverflow" => "hook_context_overflow",
        "autohand.hook.contextWarning" => "hook_context_warning",
        "autohand.hook.contextCritical" => "hook_context_critical",
        "autohand.mcp.invokeRequest" => "mcp_invoke_request",
        "autohand.mcp.toolsChanged" => "mcp_tools_changed",
        "autohand.learn.progress" => "learn_progress",
        "autohand.updateAvailable" => "update_available",
        "autohand.swarmUpdate" => "swarm_update",
        "autohand.dreamUpdate" => "dream_update",
        "autohand.schedule.triggered" => "schedule_triggered",
        "autohand.skillAttachment" => "skill_attachment",
        "autohand.peerUpdate" => "peer_update",
        "autohand.resourceUpdate" => "resource_update",
        "autohand.ping" => "ping",
        "autohand.autoresearch.start"
        | "autohand.autoresearch.status"
        | "autohand.autoresearch.pause"
        | "autohand.autoresearch.event" => "autoresearch",
        "autohand.error" => "error",
        _ => {
            return Cow::Owned(
                method
                    .strip_prefix("autohand.")
                    .unwrap_or(method)
                    .to_owned(),
            )
        }
    };
    Cow::Borrowed(known)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{AutoresearchLifecyclePhase, AutoresearchOperation, AutoresearchOperationPhase};

    #[test]
    fn maps_autoresearch_lifecycle_notification() {
        let event = event_from_notification(
            "autohand.autoresearch.status",
            json!({
                "active": true,
                "goal": "Reduce latency",
                "iteration": 2,
                "maxIterations": 8,
                "runsLogged": 3,
                "statusText": "Auto-research active",
                "subcommand": "status",
                "timestamp": "2026-07-17T00:00:00Z"
            }),
        );
        assert_eq!(event.event_type, "autoresearch");
        let decoded = event
            .autoresearch()
            .expect("autoresearch event")
            .expect("valid lifecycle event");
        match decoded {
            AutoresearchEvent::Lifecycle(lifecycle) => {
                assert_eq!(lifecycle.phase, AutoresearchLifecyclePhase::Status);
                assert_eq!(lifecycle.runs_logged, 3);
            }
            AutoresearchEvent::Operation(_) => panic!("expected lifecycle event"),
        }
    }

    #[test]
    fn maps_autoresearch_operation_notification() {
        let event = event_from_notification(
            "autohand.autoresearch.event",
            json!({
                "operation": "replay",
                "phase": "completed",
                "attemptId": "attempt-1",
                "success": true,
                "timestamp": "2026-07-17T00:00:01Z"
            }),
        );
        let decoded = event
            .autoresearch()
            .expect("autoresearch event")
            .expect("valid operation event");
        match decoded {
            AutoresearchEvent::Operation(operation) => {
                assert_eq!(operation.operation, AutoresearchOperation::Replay);
                assert_eq!(operation.phase, AutoresearchOperationPhase::Completed);
            }
            AutoresearchEvent::Lifecycle(_) => panic!("expected operation event"),
        }
    }
}
