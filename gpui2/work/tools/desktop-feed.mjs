import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const feedProvider='apps/desktop/src/updates/electron-updater/provider.ts';
export const feedCoordinator='apps/desktop/src/update-coordinator.ts';
export const feedTarget='desktop/src/update_feed_contract.rs';

export function desktopFeedContract(provider,coordinator){
  const read=(p,b)=>ts.createSourceFile(p,b.toString(),ts.ScriptTarget.Latest,true);
  const a=read(feedProvider,provider),b=read(feedCoordinator,coordinator);
  const func=name=>a.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);
  const text=n=>n?.getText().replace(/\s+/g,' ');
  const headers=func('buildDesktopFeedHeaders')?.body?.statements[0]?.expression;
  const keys=new Map([
    ['metadata.configVersion','snapshot.config_version'],['metadata.channel','snapshot.channel'],
    ['metadata.channelSource','snapshot.channel_source'],['metadata.clientVersion','client_version'],
    ['metadata.bundledDshVersion','bundled_version'],['resolveDesktopFeedPlatform(metadata.platform)','platform'],
    ['resolveDesktopFeedArch(metadata.arch)','arch'],['deviceId','device_id'],
  ]);
  if(a.parseDiagnostics.length||b.parseDiagnostics.length||!headers||!ts.isObjectLiteralExpression(headers)||
     headers.properties.length!==keys.size)throw Error('Unsupported desktop feed metadata headers');
  const values=headers.properties.map(p=>{
    const key=keys.get(p.initializer?.getText());
    if(!ts.isPropertyAssignment(p)||!ts.isStringLiteral(p.name)||!key)throw Error('Unsupported desktop feed metadata property');
    keys.delete(p.initializer.getText());
    return '        ('+rustString(p.name.text)+', '+key+'),';
  });
  const platforms=func('resolveDesktopFeedPlatform')?.body?.statements;
  const versions=text(b);
  const forward=platforms?.slice(0,-1).map(node=>{
    const condition=node.expression, output=node.thenStatement?.expression;
    if(!ts.isIfStatement(node)||!condition||!ts.isBinaryExpression(condition)||condition.left.getText()!=='platform'||
      condition.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken||!ts.isStringLiteral(condition.right)||
      !output||!ts.isStringLiteral(output))throw Error('Unsupported desktop feed platform mapping');
    const map={'darwin':'macos','win32':'windows'};
    if(!map[condition.right.text])throw Error('Unsupported Node desktop platform');
    return '        '+rustString(map[condition.right.text])+' => Some('+rustString(output.text)+'),';
  });
  if(forward?.length!==2||!versions.includes("app.isPackaged && existsSync(join(process.resourcesPath, 'app-update.yml'))")||
     !versions.includes("Number(process.env.DSH_DESKTOP_UPDATE_HTTP_IDLE_TIMEOUT_MS ?? 60_000)")||
     !versions.includes('gt(version, this.currentVersion())')||
     !text(func('resolveDesktopFeedArch')).includes("arch === 'arm64' || arch === 'x64'"))
    throw Error('Unmapped desktop feed request semantics');
  return [
    'use super::Snapshot;',
    'pub(super) const IDLE_TIMEOUT: &str = "DSH_DESKTOP_UPDATE_HTTP_IDLE_TIMEOUT_MS";',
    'pub(super) const DEFAULT_TIMEOUT_MS: u64 = 60000;',
    'pub(super) fn platform(os: &str) -> Option<&\'static str> {',
    '    match os {',...forward,'        _ => None,','    }','}',
    'pub(super) fn headers<\'a>(snapshot: &Snapshot, client_version: &\'a str, bundled_version: &\'a str, platform: &\'a str, arch: &\'a str, device_id: &\'a str) -> [(&\'static str, &\'a str); 8] {',
    '    [',...values,'    ]','}','',
  ].join('\n');
}
