//! Port of `src/rules.ts`: the image's include/exclude tables.

/// Paths dropped from every collected tree.
pub const EXCLUDE: &[&str] = &[
    "tests/**",
    "test/**",
    "__tests__/**",
    "coverage/**",
    "**/*.map",
    "**/*.tsbuildinfo",
    "**/*.tgz",
    "**/*.tar",
    "**/*.tar.gz",
    "**/*.d.ts",
    "**/*.d.mts",
    "**/*.d.cts",
];

/// Additional paths dropped from workspace and vendored packages only.
pub const EXCLUDE_WORKSPACE: &[&str] = &["src/**", "dist/**"];

/// Image paths that belong to the page, not to the worker's loader.
pub const PAGE_ASSETS: &[&str] = &[
    "node_modules/*/lib/client.js",
    "node_modules/*/lib/client.*.js",
    "node_modules/@*/*/lib/client.js",
    "node_modules/@*/*/lib/client.*.js",
];

/// Image specifiers the worker assembly requires directly.
pub const IMAGE_ENTRY_SEEDS: &[&str] = &[
    "@deepseek-ai/dsh-app-boot",
    "@deepseek-ai/dsh-cmdline",
    "@deepseek-ai/dsh-launch-environment",
    "@deepseek-ai/cordis",
];
