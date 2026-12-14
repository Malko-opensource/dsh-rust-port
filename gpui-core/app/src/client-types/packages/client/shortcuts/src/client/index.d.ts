import type {} from "../../../locale/src/client/index.js";
import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SyncedConfig } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
import type { ShortcutsConfig } from "../types.js";
import type { Shortcuts } from "../../../../../../client-modules/packages/client/shortcuts/src/client/types.js";
import type { ShortcutFixedInput } from "../../../../../../client-modules/packages/client/shortcuts/src/client/types.js";
export type { ShortcutCatalogEntry, ShortcutCommand, ShortcutContext, ShortcutGesture, Shortcuts } from "../../../../../../client-modules/packages/client/shortcuts/src/client/types.js";
export type { ShortcutFixedInput, ShortcutFixedCommand, ShortcutFixedCatalogEntry } from "../../../../../../client-modules/packages/client/shortcuts/src/client/types.js";
export type { ShortcutBinding, ShortcutCommandId, ShortcutPlatform, ShortcutRuntime } from "../binding.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        shortcuts: Shortcuts;
    }
}
export default class ShortcutsService extends Service implements Shortcuts {
    static inject: string[];
    readonly runtime: Shortcuts['runtime'];
    readonly platform: Shortcuts['platform'];
    readonly catalog: Shortcuts['catalog'];
    readonly config: Shortcuts['config'];
    readonly fixedCatalog: Shortcuts['fixedCatalog'];
    private readonly stopSequence;
    private readonly fixedListeners;
    private readonly adapter;
    private readonly keyboard;
    private active;
    private connected;
    private readonly registry;
    constructor(ctx: Context, config: SyncedConfig<ShortcutsConfig>);
    get stopSequenceMs(): number;
    register(command: Parameters<Shortcuts['register']>[0]): () => void;
    registerFixed(command: Parameters<Shortcuts['registerFixed']>[0]): () => void;
    observeFixedInput(listener: (input: ShortcutFixedInput) => void): () => void;
    private fixedInput;
    describeBinding(binding: Parameters<Shortcuts['describeBinding']>[0]): ReturnType<Shortcuts['describeBinding']>;
    private syncDefinitions;
    private failRead;
    edit(...args: Parameters<Shortcuts['edit']>): ReturnType<Shortcuts['edit']>;
    recording(active: boolean): Promise<void>;
    closeWindow(): Promise<void>;
}
