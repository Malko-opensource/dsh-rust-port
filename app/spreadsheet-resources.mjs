import {readFileSync, readdirSync} from 'node:fs';
import {createRequire} from 'node:module';
import {dirname, join} from 'node:path';
import * as Rolldown from 'spreadsheet-rolldown';
import {prepareSpreadsheetPackages} from '../tools/prepare-spreadsheet.mjs';
const require = createRequire(import.meta.url);
function excelLicenseBanner() {
    const fortune = readFileSync(join(import.meta.dirname, 'licenses/FortuneSheet.txt'), 'utf8');
    const excel = readFileSync(join(dirname(require.resolve('exceljs/package.json')), 'LICENSE'), 'utf8');
    const xml = readFileSync(join(dirname(dirname(require.resolve('fast-xml-parser'))), 'LICENSE'), 'utf8');
    const csv = readFileSync(join(dirname(require.resolve('papaparse/package.json')), 'LICENSE'), 'utf8');
    const zip = readFileSync(join(dirname(require.resolve('fflate/package.json')), 'LICENSE'), 'utf8');
    const xlsRoot = dirname(require.resolve('xlsx'));
    const xls = readdirSync(xlsRoot).filter(name => /^(LICENSE|NOTICE)(\.|$)/u.test(name)).sort()
        .map(name => readFileSync(join(xlsRoot, name), 'utf8')).join('\n');
    return ['//! Bundled spreadsheet license notices', ...`${fortune}\n${excel}\n${xml}\n${csv}\n${zip}\n${xls}`.trimEnd().split('\n').map(line => `// ${line}`)].join('\n');
}
export function spreadsheetResources() {
  return [{
        name: 'dsh-excel-worker-source', enforce: 'pre',
        resolveId(source, importer) { return importer?.split('?')[0].replaceAll('\\', '/').endsWith('/src/documents/excel/parse.js') && source === './worker.js?raw' ? '\0dsh-excel-worker-source' : null; },
        async load(id) {
            if (id !== '\0dsh-excel-worker-source')
                return null;
            prepareSpreadsheetPackages(join(import.meta.dirname, '..'));
            const parent = this;
            const worker = await Rolldown.rolldown({
                input: join(import.meta.dirname, 'src/documents/excel/worker.js'), platform: 'browser',
                resolve: { mainFields: ['browser', 'module', 'main'], aliasFields: [['browser']] },
                transform: { define: { 'process.env.NODE_ENV': JSON.stringify('production') } },
                plugins: [{
                        name: 'dsh-excel-worker-dependencies',
                        async resolveId(source, importer) {
                            if (importer?.replaceAll('\\', '/').startsWith(join(import.meta.dirname, 'src').replaceAll('\\', '/') + '/') && !source.startsWith('.'))
                                await parent.resolve(source, importer);
                            return null;
                        },
                    }],
            });
            try {
                const result = await worker.generate({ format: 'iife', minify: true, banner: excelLicenseBanner() });
                const chunk = result.output[0];
                if (result.output.length !== 1 || chunk?.type !== 'chunk' || chunk.imports.length || chunk.dynamicImports.length)
                    throw new Error('Excel parser did not emit a JavaScript chunk');
                for (const path of Object.keys(chunk.modules))
                    this.addWatchFile(path);
                return `export default ${JSON.stringify(chunk.code)};`;
            }
            finally {
                await worker.close();
            }
        },
    }, {
    name: 'spreadsheet-notices',
    generateBundle() { this.emitFile({type:'asset', fileName:'licenses/spreadsheet.txt', source:excelLicenseBanner()}); }
  }];
}
