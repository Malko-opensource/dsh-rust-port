import type { SelectOption, SelectOptionGroup } from "./contract.js";
interface OptionGroup {
    readonly group: SelectOptionGroup | undefined;
    readonly rows: readonly SelectOption[];
}
export declare function groupOptions(options: readonly SelectOption[]): OptionGroup[];
export {};
