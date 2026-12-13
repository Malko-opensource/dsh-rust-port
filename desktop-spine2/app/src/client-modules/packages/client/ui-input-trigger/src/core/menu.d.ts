import type { InputTriggerSource } from "../types.js";
import type { ExactMatch, MenuReduce, MenuState } from "./contract.js";
export declare const MENU_CLOSED: MenuState;
export declare function seedGroups(state: MenuState, sources: readonly Pick<InputTriggerSource, 'name' | 'showGroupTitle'>[]): MenuState;
export declare const menuReduce: MenuReduce;
export declare const exactMatch: ExactMatch;
