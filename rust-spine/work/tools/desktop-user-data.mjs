import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const launchers = ['apps/desktop/scripts/dev.ts','apps/desktop/scripts/development-app.ts'];
export function userDataArgument(sources) {
  const flags = launchers.map((path,i) => {
    const file=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    const flags=[];
    function visit(n) {
      if (ts.isTemplateExpression(n) && ts.isArrayLiteralExpression(n.parent)
          && n.templateSpans.length===1 && n.templateSpans[0].expression.getText(file)===(i?'options.userData':'userData')
          && n.templateSpans[0].literal.text==='' && /^--[a-z-]+=$/.test(n.head.text)) flags.push(n.head.text);
      ts.forEachChild(n,visit);
    }
    visit(file);
    if(file.parseDiagnostics.length || flags.length!==1)throw Error('Ambiguous user data switch in '+path);
    return flags[0];
  });
  if(flags[0]!==flags[1])throw Error('Desktop launchers disagree on the user data switch');
  return flags[0];
}
export function userDataSwitch(sources) {
  return 'pub const USER_DATA_SWITCH:&str='+rustString(userDataArgument(sources))+';\n';
}

