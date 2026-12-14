// Generated from the pinned provider error classifiers.
pub(super) const CONTEXT: &[&str] = &[
    "(?i)(?:^|[^a-z0-9])context[\\s_-](?:length|window)[\\s_-](?:exceed(?:ed|s)?|overflow(?:ed)?|limit[\\s_-]exceeded)(?:$|[^a-z0-9])",
    "(?i)(?-u:\\b)(?:maximum|max)(?:\\s+(?:allowed|supported))?\\s+context\\s+(?:length|window)(?-u:\\b)",
    "(?i)(?-u:\\b)(?:request|prompt|input|messages?)\\s+(?:is\\s+|are\\s+)?too\\s+(?:large|long)\\s+for\\s+(?:(?:this|the)\\s+)?(?:model(?:'s)?\\s+)?context(?:\\s+window)?(?-u:\\b)",
    "(?i)(?-u:\\b)(?:input|prompt|request)\\s+(?:is\\s+)?too\\s+(?:long|large)\\s+for\\s+(?:this|the)\\s+model(?-u:\\b)",
    "(?i)(?-u:\\b)(?:input|prompt|request|messages?)(?-u:\\b).{0,40}(?-u:\\b)(?:exceed(?:s|ed)?|overflows?|is\\s+larger\\s+than)(?-u:\\b).{0,40}(?-u:\\b)(?:the\\s+)?(?:model(?:'s)?\\s+)?context(?:\\s+(?:length|window))?(?-u:\\b)",
];
pub(super) const QUOTA: &[&str] = &[
    "(?i)(?-u:\\b)insufficient[\\s_-]+(?:quota|balance|credits?)(?-u:\\b)",
    "(?i)(?-u:\\b)(?:quota|usage[\\s_-]+limit)[\\s_-]+(?:exceeded|exhausted|reached)(?-u:\\b)",
    "(?i)(?-u:\\b)exceed(?:ed|s)?[\\s_-]+(?:(?:your|the)[\\s_-]+)?(?:current[\\s_-]+)?quota(?-u:\\b)",
    "(?i)(?-u:\\b)(?:balance|credits?)[\\s_-]+(?:exhausted|depleted)(?-u:\\b)",
    "(?i)(?-u:\\b)out[\\s_-]+of[\\s_-]+(?:credits?|budget)(?-u:\\b)",
];
