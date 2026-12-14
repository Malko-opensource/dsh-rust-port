#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SECTION_ORDERS() -> Value {
    const LITERAL: D = D::Object(&[("HARNESS_IDENTITY", D::Number(f64::from_bits(0xc08f400000000000))),
("DEPLOYMENT_PERSONA_PREFIX", D::Number(f64::from_bits(0x0000000000000000))),
("PLAN_POLICY", D::Number(f64::from_bits(0x407f400000000000))),
("TEAM_POLICY", D::Number(f64::from_bits(0x4082c00000000000))),
("PTC_ONLY", D::Number(f64::from_bits(0x4089000000000000))),
("FILE_REFERENCE", D::Number(f64::from_bits(0x408c200000000000))),
("TOOL_BASH", D::Number(f64::from_bits(0x408f400000000000))),
("TOOL_PWSH", D::Number(f64::from_bits(0x408f900000000000))),
("TOOL_READ", D::Number(f64::from_bits(0x4091300000000000))),
("TOOL_WRITE", D::Number(f64::from_bits(0x4092c00000000000))),
("TOOL_EDIT", D::Number(f64::from_bits(0x4094500000000000))),
("TOOL_APPLY_PATCH", D::Number(f64::from_bits(0x4095180000000000))),
("TOOL_GLOB", D::Number(f64::from_bits(0x4095e00000000000))),
("TOOL_GREP", D::Number(f64::from_bits(0x4097700000000000))),
("TOOL_JOBS", D::Number(f64::from_bits(0x4099000000000000))),
("TOOL_PTY", D::Number(f64::from_bits(0x409a900000000000))),
("TOOL_PTY_PANEL", D::Number(f64::from_bits(0x409ab80000000000))),
("TOOL_WEB_SEARCH", D::Number(f64::from_bits(0x409f400000000000))),
("TOOL_WEB_FETCH", D::Number(f64::from_bits(0x40a0680000000000))),
("TOOL_LSP", D::Number(f64::from_bits(0x40a1300000000000))),
("TOOL_SESSION_QUERY", D::Number(f64::from_bits(0x40a1f80000000000))),
("TOOL_GOAL", D::Number(f64::from_bits(0x40a2c00000000000))),
("TOOL_SCHEDULE", D::Number(f64::from_bits(0x40a3880000000000))),
("TOOL_WORKFLOW", D::Number(f64::from_bits(0x40a4500000000000))),
("TOOL_RALPH", D::Number(f64::from_bits(0x40a5180000000000))),
("TOOL_SUBAGENT", D::Number(f64::from_bits(0x40a5e00000000000))),
("TOOL_REPORT", D::Number(f64::from_bits(0x40a6a80000000000))),
("TOOL_COMPUTER_USE", D::Number(f64::from_bits(0x40a7700000000000))),
("MCP_SERVERS", D::Number(f64::from_bits(0x40a8380000000000))),
("TOOLS_SDK", D::Number(f64::from_bits(0x40b3880000000000))),
("DELIVERABLE_FILE_REFERENCES", D::Number(f64::from_bits(0x40c1940000000000))),
("STRUCTURED_OUTPUT", D::Number(f64::from_bits(0x40c3560000000000))),
("HARNESS_SOURCE", D::Number(f64::from_bits(0x40c3880000000000))),
("WEB_SURFACE", D::Number(f64::from_bits(0x40c3ba0000000000))),
("DEPLOYMENT_PERSONA_SUFFIX", D::Number(f64::from_bits(0x40c3ec0000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONTEXT_ORDERS() -> Value {
    const LITERAL: D = D::Object(&[("WORKING_DIRECTORY", D::Number(f64::from_bits(0x4059000000000000))),
("SANDBOX_POLICY", D::Number(f64::from_bits(0x405b800000000000))),
("APPROVAL_POLICY", D::Number(f64::from_bits(0x405cc00000000000))),
("SUBAGENT_DELEGATION", D::Number(f64::from_bits(0x405e000000000000))),
("HARNESS_SOURCE", D::Number(f64::from_bits(0x4069000000000000))),
("WEB_SURFACE", D::Number(f64::from_bits(0x406a400000000000))),
("PLUGIN_CLIS", D::Number(f64::from_bits(0x406b800000000000)))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
