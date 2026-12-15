import {readFileSync} from 'node:fs';
import ts from 'typescript';

// ASCII transport also works through Windows PowerShell 5.1's OEM console.
const path=new URL('../upstream/adapters/apps/desktop/src/locale.ts',import.meta.url);
const source=ts.createSourceFile('locale.ts',readFileSync(path,'utf8'),ts.ScriptTarget.Latest,true);
const declarations=new Map(source.statements.filter(ts.isVariableStatement)
  .flatMap(node=>[...node.declarationList.declarations]).map(node=>[node.name.getText(source),node.initializer]));
const locales=declarations.get('dictionaries');
if (!locales || !ts.isObjectLiteralExpression(locales)) throw Error('Missing desktop locale map');
const names=['welcomeTitle','welcomeSignIn','welcomeApiKey','welcomeKeyPlaceholder','welcomeKeySave','welcomeKeyLater'];
const rows=locales.properties.map(property=>{
  const locale=property.name.getText(source);
  let obj=declarations.get(locale);
  while(obj && (ts.isAsExpression(obj)||ts.isSatisfiesExpression(obj))) obj=obj.expression;
  if(!obj||!ts.isObjectLiteralExpression(obj))throw Error('Invalid desktop locale '+locale);
  const dictionary=Object.fromEntries(obj.properties.filter(ts.isPropertyAssignment).map(p=>[p.name.getText(source),p.initializer]));
  const selected=names.map(name=>{
    if(!dictionary[name] || !ts.isStringLiteral(dictionary[name]))throw Error('Missing desktop Welcome label '+locale+'.'+name);
    return [name,dictionary[name].text];
  });
  return {locale,...Object.fromEntries(selected)};
});
process.stdout.write(Buffer.from(JSON.stringify(rows),'utf8').toString('base64'));
