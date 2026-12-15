import ts from 'typescript';
import {nativeConfigCatalog, pluginConfig} from './plugin-config.mjs';

export const officeProfileSource = 'packages/document/office-kit/src/index.ts';
export const officeProfileTarget = 'runtime/src/office_profile_schema.rs';

// Reuse the ordinary Schemastery compiler. Only the deployment path, optional arrays,
// and nonblank-family predicate need a host-specific interpretation.
export function officeProfileSchema(sources) {
  const tree = ts.createSourceFile(officeProfileSource, sources.get(officeProfileSource).toString(), ts.ScriptTarget.Latest, true);
  const declarations = tree.statements.flatMap(row => row.declarationList?.declarations ?? []);
  const init = name => declarations.find(row => row.name.text === name)?.initializer;
  const renderer = init('RENDERER')?.getText(tree);
  const fields = init('Config')?.arguments?.[0]?.properties;
  if (!renderer || !fields) throw Error('Missing Office configuration');
  const lowered = fields.map(field => {
    const name = field.name.text;
    let expr = field.initializer.getText(tree);
    if (name === 'outputDirectory') {
      if (expr !== "z.string().min(1).default(dshHomePath('office-kit', 'outputs'))") throw Error('Changed Office output root');
      expr = 'z.string().min(1)';
    } else if (name === 'fontDirectories' || name === 'fontFallbacks') {
      if (!expr.endsWith(".extra('default', undefined)")) throw Error('Changed optional Office font list');
      expr = expr.slice(0, -".extra('default', undefined)".length);
      if (name === 'fontFallbacks') {
        if (!expr.includes('.pattern(/\\S/)')) throw Error('Changed Office font family validation');
        expr = expr.replace('.pattern(/\\S/)', '');
      }
    } else if (name === 'renderers') {
      expr = expr.replaceAll('z.array(RENDERER)', 'z.array(' + renderer + ')');
    }
    return name + ': ' + expr;
  });
  const source = "import z from '@deepseek-ai/schemastery';\nexport const Config = z.object({" + lowered.join(',\n') + '});';
  const entry = pluginConfig(officeProfileSource, source)?.find(row => row.owner === 'Config');
  if (!entry) throw Error('Unsupported Office configuration schema');
  for (const name of ['fontDirectories', 'fontFallbacks']) delete entry.schema.fields[name].fallback;
  return nativeConfigCatalog([[officeProfileSource, [entry]]], 'lookup_office_profile');
}
