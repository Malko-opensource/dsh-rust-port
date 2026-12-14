import { GuideArtworkBrowser } from "../../../../../../guide-artwork.js";
/** Browser tab kind. */
export const BROWSER_KIND = 'browser';
/** Browser implementation identity and keyed Slot dispatch key. */
export const BROWSER_ID = '@deepseek-ai/dsh-client-ui-sidebar-browser';
/** Build the Browser type with locale-live copy. */
export function browserDefinition(t) {
    return {
        id: BROWSER_ID,
        kind: BROWSER_KIND,
        multiple: true,
        priority: 'builtin',
        title: () => t('type.label'),
        guide: [{
                id: 'new', commandId: 'browser.new', order: 30, title: () => t('guide.title'),
                description: () => t('guide.description'), icon: GuideArtworkBrowser,
            }],
    };
}
