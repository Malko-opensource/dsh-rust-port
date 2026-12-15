import { parseFileAddress } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
export const TEXTPREVIEW_KIND = 'text';
export const TEXTPREVIEW_ID = '@deepseek-ai/dsh-client-ui-sidebar-documentpreview';
export function basenameOf(address) {
    const name = address.slice(address.lastIndexOf('/') + 1);
    if (name === '')
        return address;
    try {
        return decodeURIComponent(name);
    }
    catch {
        return name;
    }
}
export function textDefinition() {
    return {
        id: TEXTPREVIEW_ID,
        kind: TEXTPREVIEW_KIND,
        patterns: ['dsh-resource://file/[\\s\\S]+'],
        priority: 'fallback',
        canOpen: address => parseFileAddress(address)?.scope === 'session',
        title: basenameOf,
    };
}
