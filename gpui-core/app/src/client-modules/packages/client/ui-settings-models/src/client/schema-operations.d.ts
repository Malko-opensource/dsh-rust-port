import type { SettingsSchemaService } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
export type SettingsSchemaOperations = Pick<SettingsSchemaService, 'rehydrate' | 'validate' | 'nodeAtPath' | 'getPath' | 'hasPath' | 'setPath' | 'deletePath'>;
export declare function createSettingsSchemaOperations(service: SettingsSchemaService): SettingsSchemaOperations;
