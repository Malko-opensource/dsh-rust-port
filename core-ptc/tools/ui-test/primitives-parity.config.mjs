// The shared ui-test config plus source resolution of the original install's unbuilt workspace utilities, which
// originals such as DiffBlock, WebBlock, DetailDocument, MarkdownText and CodeBlock import through code-highlighting.
// Run: npx vitest run --config tools/ui-test/primitives-parity.config.mjs tools/ui-test/primitives-parity.test.js
import {ORIGINAL_ROOT} from '../sibling-repos.mjs';
import {mergeConfig} from 'vitest/config';
import base from './vitest.config.mjs';

const originalPackages=ORIGINAL_ROOT+'/packages/';
const sources={
  '@deepseek-ai/dsh-util-code-language':'util/code-language/src/index.ts',
  '@deepseek-ai/dsh-util-workspace-path':'util/workspace-path/src/index.ts',
  '@deepseek-ai/dsh-util-file-drag':'util/file-drag/src/index.ts',
  '@deepseek-ai/dsh-client-store':'client/store/src/index.ts',
};
process.env.PRIMITIVES_PARITY_SOURCES='1';
export default mergeConfig(base,{plugins:[{name:'original-workspace-sources',enforce:'pre',
  resolveId(source,importer) {
    if(!importer?.startsWith(originalPackages) || !Object.hasOwn(sources,source)) return null;
    return originalPackages+sources[source];
  }}]});
