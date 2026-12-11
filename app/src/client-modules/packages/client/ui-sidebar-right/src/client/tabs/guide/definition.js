import { GUIDE_KIND } from "../../contract/seed.js";
export const GUIDE_ID = '@deepseek-ai/dsh-client-ui-sidebar-right/guide';
export function guideDefinition(t) {
    return {
        id: GUIDE_ID,
        kind: GUIDE_KIND,
        priority: 'builtin',
        title: () => t('tab.guide.title'),
    };
}
