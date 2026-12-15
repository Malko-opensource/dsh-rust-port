#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_zh() -> Value {
    const LITERAL: D = D::Object(&[("stopped", D::Text("已停止 {count} 个会话。")),
("nothingToStop", D::Text("没有正在运行的会话。")),
("reset", D::Text("已重置 {count} 个会话，下一轮对话将使用新的上下文。")),
("nothingToReset", D::Text("没有可重置的会话。")),
("noSession", D::Text("当前聊天还没有会话。")),
("denied", D::Text("你没有权限执行这个命令。")),
("done", D::Text("已完成。")),
("interrupted", D::Text("该命令此前已开始执行，但结果未能落盘（结果未知，未重复执行）。")),
("helpTitle", D::Text("可用命令：")),
("colon", D::Text("：")),
("describe", D::Object(&[("stop", D::Text("停止正在运行的会话")),
("clear", D::Text("清空会话（重置上下文）")),
("new", D::Text("开启新会话（重置上下文）")),
("status", D::Text("查看会话状态")),
("help", D::Text("显示这个帮助"))])),
("status", D::Object(&[("session", D::Text("会话")),
("model", D::Text("模型")),
("state", D::Text("状态")),
("queued", D::Text("排队消息")),
("activity", D::Text("最近活动")),
("running", D::Text("运行中")),
("idle", D::Text("空闲"))])),
("age", D::Object(&[("seconds", D::Text("{count} 秒前")),
("minutes", D::Text("{count} 分钟前")),
("hours", D::Text("{count} 小时前"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_en() -> Value {
    const LITERAL: D = D::Object(&[("stopped", D::Text("Stopped {count} session(s).")),
("nothingToStop", D::Text("No session is running.")),
("reset", D::Text("Reset {count} session(s); the next turn starts from a fresh context.")),
("nothingToReset", D::Text("No session to reset.")),
("noSession", D::Text("This chat has no session yet.")),
("denied", D::Text("You are not allowed to run this command.")),
("done", D::Text("Done.")),
("interrupted", D::Text("This command was already started before its result could be recorded (outcome unknown; not re-run).")),
("helpTitle", D::Text("Commands:")),
("colon", D::Text(": ")),
("describe", D::Object(&[("stop", D::Text("Stop the running session")),
("clear", D::Text("Clear the session (reset context)")),
("new", D::Text("Start a new session (reset context)")),
("status", D::Text("Show the session status")),
("help", D::Text("Show this help"))])),
("status", D::Object(&[("session", D::Text("Session")),
("model", D::Text("Model")),
("state", D::Text("State")),
("queued", D::Text("Queued")),
("activity", D::Text("Last active")),
("running", D::Text("running")),
("idle", D::Text("idle"))])),
("age", D::Object(&[("seconds", D::Text("{count}s ago")),
("minutes", D::Text("{count}m ago")),
("hours", D::Text("{count}h ago"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
