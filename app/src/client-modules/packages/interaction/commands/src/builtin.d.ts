import type { CommandDescriptor } from "../../../../../gateway/declarations/packages/interaction/commands/src/types.js";
declare const BUILTINS: {
    readonly goal: "@deepseek-ai/dsh-command-goal";
    readonly plan: "@deepseek-ai/dsh-plan-mode";
    readonly feedback: "@deepseek-ai/dsh-command-feedback";
    readonly compact: "@deepseek-ai/dsh-command-compact";
    readonly permission: "@deepseek-ai/dsh-permission-presets";
    readonly export: "@deepseek-ai/dsh-session-log-export";
};
export type BuiltinCommandName = keyof typeof BUILTINS;
export declare const builtinCommandTokens: {
    readonly en: {
        readonly goal: "goal";
        readonly plan: "plan";
        readonly feedback: "feedback";
        readonly compact: "compact";
        readonly permission: "permission";
        readonly export: "export";
    };
    readonly zh: {
        readonly goal: "目标";
        readonly plan: "计划";
        readonly feedback: "反馈";
        readonly compact: "压缩";
        readonly permission: "权限";
        readonly export: "导出";
    };
};
export declare function builtinCommandName(descriptor: CommandDescriptor): BuiltinCommandName | undefined;
export declare function resolveCommand(token: string, descriptors: readonly CommandDescriptor[]): CommandDescriptor | undefined;
export {};
