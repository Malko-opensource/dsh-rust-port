import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const journalSource='apps/desktop/src/update-journal.ts';
export const journalMain='apps/desktop/src/main.ts';
export const journalTarget='runtime/src/desktop_update_journal_contract.rs';

const compact=node=>node?.getText().replace(/\s+/gu,' ');
function expect(ok,label){if(!ok)throw Error('Unsupported desktop update journal '+label);}

export function desktopUpdateJournal(bytes,mainBytes){
  const read=(path,raw)=>ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  const source=read(journalSource,bytes),main=read(journalMain,mainBytes);
  expect(!source.parseDiagnostics.length&&!main.parseDiagnostics.length,'syntax');
  const types=source.statements.find(node=>ts.isTypeAliasDeclaration(node)&&node.name.text==='DesktopUpdateJournalAction')?.type;
  expect(types&&ts.isUnionTypeNode(types)&&types.types.every(node=>ts.isLiteralTypeNode(node)&&ts.isStringLiteral(node.literal)),'actions');
  const actions=types.types.map(node=>node.literal.text);
  const initializer=source.statements.filter(ts.isVariableStatement).flatMap(statement=>[...statement.declarationList.declarations])
    .find(node=>node.name.getText()==='ERROR_CODES')?.initializer;
  expect(initializer&&ts.isAsExpression(initializer)&&ts.isArrayLiteralExpression(initializer.expression)&&
    initializer.expression.elements.every(ts.isStringLiteral),'codes');
  const codes=initializer.expression.elements.map(node=>node.text);
  const mainText=compact(main);
  const env=mainText.match(/const journalDirectory = process\.env\.([A-Z_]+) const updateJournal = journalDirectory === undefined \? undefined : new DesktopUpdateJournal\(journalDirectory, app\.getVersion\(\)\)/u);
  const owner=source.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='DesktopUpdateJournal');
  const methods=new Map(owner?.members.filter(ts.isMethodDeclaration).map(node=>[node.name.getText(),compact(node.body)]));
  const ctor=compact(owner?.members.find(ts.isConstructorDeclaration)?.body);
  const whitelist=compact(source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='desktopUpdateJournalState')?.body);
  const fallback=whitelist?.match(/ERROR_CODES\.find\(code => state\.message\?\.includes\(code\)\) \?\? '([^']+)'/u);
  const version=methods.get('append')?.match(/JSON\.stringify\(\{ schemaVersion: (\d+), sequence: this\.sequence\+\+, time: new Date\(\)\.toISOString\(\), pid: process\.pid, version: this\.version, \.\.\.fields \}\)/u);
  expect(env&&ctor?.includes("writeFileSync(this.path, '', { flag: 'wx', mode: 0o600, flush: true })")&&
    ctor.includes("this.action('started')")&&ctor.includes('if (!isAbsolute(directory))')&&
    ctor.includes('${Date.now()}-${randomUUID()}.jsonl')&&version&&methods.get('append').includes('{ flush: true }'),'persistence');
  expect(fallback&&whitelist.includes('phase: state.phase')&&
    whitelist.includes('state.version !== undefined ? { targetVersion: state.version }')&&
    whitelist.includes("state.phase === 'downloading' && state.percent !== undefined ? { percent: Math.floor(state.percent) }")&&
    whitelist.includes('failedOperation: state.failedOperation')&&methods.get('state')?.includes("if (encoded === this.previousState) return this.append({ event: 'state', ...fields }) this.previousState = encoded")&&
    methods.get('action')==='{ this.append({ event: action }) }','state projection');
  const labels=actions.map(action=>action.split('-').map(part=>part[0].toUpperCase()+part.slice(1)).join(''));
  return ['// Generated from the pinned desktop update journal.',
    'pub const DIRECTORY_ENV: &str = '+rustString(env[1])+';',
    'pub(super) const SCHEMA_VERSION: u64 = '+version[1]+';',
    'pub(super) const UNCLASSIFIED: &str = '+rustString(fallback[1])+';',
    'pub(super) const CODES: &[&str] = &[',...codes.map(code=>'    '+rustString(code)+','),'];',
    '#[derive(Clone, Copy)]','pub enum Action {',...labels.map(label=>'    '+label+','),'}',
    'impl Action {','    pub(super) fn label(self) -> &\'static str {','        match self {',
    ...labels.map((label,i)=>'            Self::'+label+' => '+rustString(actions[i])+','),
    '        }','    }','}','',
  ].join('\n');
}
