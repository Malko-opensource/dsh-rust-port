//! `@deepseek-ai/dsh-command-goal` (packages/goal/command-goal): the
//! human-facing `/goal` command over `ctx.goals`.
use super::goal::{GoalRef, GoalService, GoalView};
use super::interim_host::AgentControl;
use super::{js_trim, text_block, user_message, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::Context;
use serde_json::{json, Value};
use std::sync::Arc;

const USAGE: &str = "Usage: /goal [<objective>|clear|edit <objective>|pause|resume]";

/// `GoalCommand`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoalCommand {
    Show,
    Create(String),
    Edit(String),
    InvalidEdit,
    Pause,
    Resume,
    Clear,
}

/// `parseGoalCommand(rawInput)`.
pub fn parse_goal_command(raw_input: &str) -> GoalCommand {
    let input = js_trim(raw_input);
    if input.is_empty() {
        return GoalCommand::Show;
    }
    match input.to_lowercase().as_str() {
        "clear" => return GoalCommand::Clear,
        "pause" => return GoalCommand::Pause,
        "resume" => return GoalCommand::Resume,
        "edit" => return GoalCommand::InvalidEdit,
        _ => {}
    }
    let mut chars = input.chars();
    let head: String = chars.by_ref().take(4).collect();
    if head.eq_ignore_ascii_case("edit") && chars.next().is_some_and(crate::js_text::space_char) {
        return GoalCommand::Edit(js_trim(&input[4..]).to_owned());
    }
    GoalCommand::Create(input.to_owned())
}

fn command_hint(goal: &GoalView) -> &'static str {
    match goal.goal.phase.as_str() {
        "active" if goal.activation == "armed" => "/goal edit <objective>, /goal pause, /goal clear",
        "complete" => "/goal <objective>, /goal clear",
        _ => "/goal edit <objective>, /goal resume, /goal clear",
    }
}

/// `renderGoal(title, goal)` text.
pub fn render_goal(title: &str, goal: &GoalView) -> String {
    let mut lines = vec![title.to_owned(), format!("Status: {}", goal.goal.phase)];
    if goal.goal.phase == "blocked" {
        if let Some(reason) = &goal.goal.blocked_reason {
            lines.push(format!("Blocker: {}: {}", reason.code, reason.message));
        }
    }
    lines.push(format!("Objective: {}", goal.goal.objective));
    lines.push(format!(
        "Rounds: {}/{}",
        goal.rounds_started, goal.goal.max_goal_rounds
    ));
    lines.push(format!("Activation: {}", goal.activation));
    lines.push(String::new());
    lines.push(format!("Commands: {}", command_hint(goal)));
    lines.join("\n")
}

fn success(text: String) -> CommandResult {
    CommandResult::Success {
        text: Some(text),
        source_event_seq: None,
    }
}

fn error(text: String) -> CommandResult {
    CommandResult::Error { text }
}

fn missing_goal(action: &str) -> CommandResult {
    error(format!(
        "No goal is currently set; /goal {action} requires one. {USAGE}"
    ))
}

fn current_ref(goal: &GoalView) -> GoalRef {
    goal.goal.goal_ref()
}

fn submit_objective_attachments(invocation: &CommandInvocation) -> Result<(), HarnessError> {
    if invocation.attachments.is_empty() {
        return Ok(());
    }
    let mut content = invocation.attachments.clone();
    content.push(text_block("Reference attachments for the goal objective."));
    AgentControl::followup(
        &invocation.agent,
        &user_message(content, json!({"kind": "user"})),
    )
    .map_err(|message| HarnessError::new("Error", message, ""))
}

fn run(goals: &GoalService, invocation: &CommandInvocation) -> Result<CommandResult, HarnessError> {
    let agent = &invocation.agent;
    let command = parse_goal_command(&invocation.raw_input);
    let current = goals.get(agent)?;
    Ok(match command {
        GoalCommand::Show => match &current {
            None => success(format!("No goal is currently set.\n{USAGE}")),
            Some(goal) => success(render_goal("Goal", goal)),
        },
        GoalCommand::InvalidEdit => error(format!(
            "Goal editing requires a replacement objective.\n{USAGE}"
        )),
        GoalCommand::Create(objective) => {
            if let Some(goal) = current.as_ref().filter(|goal| goal.goal.phase != "complete") {
                return Ok(error(format!(
                    "A goal is already {}. Use /goal edit <objective> to change it or /goal clear before replacing it.",
                    goal.goal.phase
                )));
            }
            let created = goals.create(agent, &super::goal::CreateGoalRequest {
                objective,
                max_goal_rounds: None,
            })?;
            submit_objective_attachments(invocation)?;
            success(render_goal("Goal created", &created))
        }
        GoalCommand::Edit(objective) => {
            let Some(goal) = current else {
                return Ok(missing_goal("edit"));
            };
            if goal.goal.phase == "complete" {
                let replaced = goals.create(agent, &super::goal::CreateGoalRequest {
                    objective,
                    max_goal_rounds: None,
                })?;
                submit_objective_attachments(invocation)?;
                return Ok(success(render_goal("Goal created", &replaced)));
            }
            let edited = goals.edit(agent, &current_ref(&goal), &super::goal::EditGoalRequest {
                objective: Some(objective),
                max_goal_rounds: None,
            })?;
            submit_objective_attachments(invocation)?;
            success(render_goal("Goal updated", &edited))
        }
        GoalCommand::Pause => match current {
            None => missing_goal("pause"),
            Some(goal) => success(render_goal("Goal paused", &goals.pause(agent, &current_ref(&goal))?)),
        },
        GoalCommand::Resume => match current {
            None => missing_goal("resume"),
            Some(goal) => success(render_goal("Goal resumed", &goals.resume(agent, &current_ref(&goal))?)),
        },
        GoalCommand::Clear => match current {
            None => success("No goal to clear.".into()),
            Some(goal) => {
                goals.clear(agent, &current_ref(&goal))?;
                success("Goal cleared.".into())
            }
        },
    })
}

/// `executeGoalCommand(ctx, invocation)`.
pub fn execute_goal_command(
    goals: &GoalService,
    invocation: &CommandInvocation,
) -> Result<CommandResult, String> {
    let command = parse_goal_command(&invocation.raw_input);
    if !invocation.attachments.is_empty()
        && !matches!(command, GoalCommand::Create(_) | GoalCommand::Edit(_))
    {
        return Ok(error(
            "Attachments only accompany a goal objective: /goal <objective> or /goal edit <objective>."
                .into(),
        ));
    }
    match run(goals, invocation) {
        Ok(result) => Ok(result),
        Err(failure) if failure.name == "GoalError" && failure.code != "GOAL_STATE_CORRUPT" => {
            Ok(error(
                "The goal command is not valid for the current state. Run /goal to view available commands."
                    .into(),
            ))
        }
        Err(failure) => Err(failure.message),
    }
}

struct CommandGoalPlugin;

impl Plugin for CommandGoalPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-command-goal"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["commands", "goals"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let commands = ctx
            .get::<Commands>("commands")
            .ok_or("commands service is unavailable")?;
        let goals = ctx
            .get::<GoalService>("goals")
            .ok_or("goals service is unavailable")?;
        // The original also declares `input.hint` (index.ts:196); the Rust
        // commands registry has no hint field yet.
        commands.register(
            ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-command-goal".into()),
                name: "goal".into(),
                description: "Set or view the goal for a long-running task".into(),
                accepts_attachments: true,
                record_input: true,
                handler: Arc::new(move |invocation: CommandInvocation| {
                    let goals = goals.clone();
                    Box::pin(async move { execute_goal_command(&goals, &invocation) })
                }),
            },
        )?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-command-goal")
        .then(|| Arc::new(CommandGoalPlugin) as Arc<dyn Plugin>)
}
