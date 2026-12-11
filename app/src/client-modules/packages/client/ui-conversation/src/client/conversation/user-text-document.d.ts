import type { UserTextDocumentInput, UserTextNode, UserTextRule } from "../contract/user-text.js";
export declare class UserTextDocument {
    private text;
    private rules;
    private initial;
    private output;
    private readonly matchers;
    private complete;
    private evaluating;
    evaluate(input: UserTextDocumentInput, rules: readonly UserTextRule[]): readonly UserTextNode[];
    private prepare;
    private reconcile;
}
