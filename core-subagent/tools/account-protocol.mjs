import ts from 'typescript';

const pkg = 'packages/account/deepseek-account/src/';
export const accountProtocolSources = [
  pkg + 'protocol.ts', pkg + 'client-metadata.ts', pkg + 'types.ts', pkg + 'index.ts',
  'apps/desktop/src/client-metadata.ts', 'apps/desktop/src/main.ts', 'scripts/client-build-environment.ts', 'package.json',
];
export const accountProtocolTarget = 'runtime/src/account_protocol/contract.rs';

function nodes(node, predicate) {
  const found = [];
  const walk = n => { if (predicate(n)) found.push(n); ts.forEachChild(n, walk); };
  walk(node);
  return found;
}
function ident(tree, name) {
  const decl = nodes(tree, n => (ts.isFunctionDeclaration(n) || ts.isVariableDeclaration(n) || ts.isMethodDeclaration(n) || ts.isTypeAliasDeclaration(n)) && n.name?.getText() === name)[0];
  if (!decl) throw Error('Missing account declaration ' + name);
  return decl;
}
function strings(node) { return nodes(node, ts.isStringLiteral).map(n => n.text); }
function verify(node, ...rules) {
  const src = node.getText().replace(/\s+/g, ' ');
  for (const rule of rules) if (!src.includes(rule)) throw Error('Unreviewed account contract ' + rule);
}
function endpoint(f) {
  const path = nodes(f,ts.isTemplateSpan).map(n => n.literal.text).find(s => s.startsWith('/'));
  if (!path) throw Error('Missing fixed account destination');
  return path;
}
export function accountProtocolContract(inputs) {
  const [protocol,metadata,types,provider,desktop,main,build] = accountProtocolSources.slice(0,-1).map(p => {
    const tree = ts.createSourceFile(p,inputs.get(p).toString(),ts.ScriptTarget.Latest,true);
    if (tree.parseDiagnostics.length) throw Error('Invalid account contract ' + p);
    return tree;
  });
  const version = JSON.parse(inputs.get('package.json').toString()).version;
  verify(ident(build,'repositoryVersion'),"resolve(root, 'package.json')","typeof manifest.version !== 'string'");
  if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) throw Error('Invalid client version');
  const token = ident(protocol,'ACCOUNT_TOKEN_HEADER').initializer.text;
  const headerArgs = nodes(ident(protocol,'platformHeaders'),ts.isArrayLiteralExpression)[0];
  const reserved = headerArgs.elements.map(n => n.getText() === 'ACCOUNT_TOKEN_HEADER' ? token : n.text);
  const request = ident(protocol,'platformRequest');
  const limit = nodes(request,ts.isBinaryExpression).find(n=>n.left.getText()==='size' && n.operatorToken.kind===ts.SyntaxKind.GreaterThanToken).right.text;
  verify(request,"redirect: 'error'",'response.status === 401','!response.ok || response.body === null','z.literal(40003)','reader.cancel()', "Buffer.concat(chunks).toString('utf8')",'parsed.data.data.biz_code !== 0');
  verify(ident(protocol,'envelope'),'z.literal(0)','biz_code: z.number().int()', 'biz_data: z.unknown()');
  verify(ident(protocol,'initialization'),'authorize_url: z.url()', 'authorize_id: z.string().min(1)', 'expires_in: z.number().positive()');
  verify(ident(protocol,'exchange'),'token: z.string().regex(/^[\\x21-\\x7e]+$/)', 'authorized_url: z.url()', 'user: z.unknown().optional()');
  verify(ident(protocol,'loginOrigin'),'Number(explicitPort) === 0','url.username || url.password','url.pathname');
  verify(ident(protocol,'browserUrl'),'url.origin === origin', "rewriteOrigin && url.protocol === 'https:'", 'url.pathname !== path || url.username || url.password || url.hash');
  verify(ident(protocol,'platformOrigin'),'url.username || url.password', 'allowLoopbackHttp && loopback');
  verify(ident(metadata,'platformClientHeaders'),"'x-client-bundle-id': ''","'x-client-platform': 'web'",'platformWireLocale(client.locale)','String(client.timezoneOffsetSeconds)');
  verify(ident(metadata,'mergePlatformCookies'),"header.split(';')","pair.indexOf('=')",'separator < 1','cookies.set(');
  verify(ident(desktop,'desktopClientMetadata'),'desktopClientVersion()', '-new Date().getTimezoneOffset() * 60');
  verify(ident(main,'platformLoginUrl'),"set('theme', nativeTheme.shouldUseDarkColors ? 'dark' : 'light')");
  verify(ident(provider,'run'),"code_challenge_method: 'S256'","state, redirect_uri: redirectUri, locale: attempt.locale","login_source: attempt.loginSource","code: receivedCode, code_verifier: verifier, redirect_uri: redirectUri","device_id: identity.id","set('login_source', attempt.loginSource)",'now + init.data.expires_in * 1000');
  verify(ident(provider,'cancelRequest'),'{ authorize_id: authorizeId, code_verifier: verifier }');
  const signup = nodes(provider,n=>ts.isCallExpression(n)&&n.expression.getText()==='this.request').map(n=>n.arguments[0].text);
  const pages = nodes(ident(provider,'run'),n=>ts.isCallExpression(n)&&n.expression.getText()==='browserUrl').map(n=>n.arguments[2].text);
  const account = strings(ident(protocol,'requestAccount')).filter(s=>s.startsWith('/'));
  const [win,mac] = strings(ident(metadata,'desktopClientHeaders')).filter(s=>s.startsWith('desktop-'));
  const loc = strings(ident(metadata,'platformWireLocale')).filter(s=>s.includes('_'));
  const event = strings(ident(types,'AccountNotificationEvent'));
  const path = f => endpoint(ident(protocol,f));
  const prefix = path('requestPlatform');
  const defaults = name => {
    const value = nodes(provider,n=>ts.isPropertyAssignment(n)&&n.name.getText()===name)[0].initializer;
    if (value.expression.name.text !== 'default') throw Error('Expected account timeout default ' + name);
    return Number(value.arguments[0].text);
  };
  const fields = {CLIENT_VERSION:version, TOKEN_HEADER:token, INIT:prefix+signup[0], EXCHANGE:prefix+signup[1], CANCEL:prefix+signup[2],
    AUTHORIZE:pages[0], AUTHORIZED:pages[1], CURRENT:account[0], SUMMARY:account[1], LIST:path('requestNotifications'),
    CONTENT_PREFIX:path('requestNotificationContent'), EVENT:path('requestNotificationEvent'), LOGOUT:path('logoutAccount'),
    WINDOWS:win, MAC:mac, ZH:loc[0], EN:loc[1], DISPLAYED:event[0], CTA_CLICKED:event[1], DISMISSED:event[2]};
  if (Object.values(fields).some(x=>!x || x.includes('undefined'))) throw Error('Missing account source field');
  return ['// Generated from the pinned account provider, client metadata and build version.',
    ...Object.entries(fields).map(([k,v])=>'pub(super) const '+k+': &str = '+JSON.stringify(v)+';'),
    'pub(super) const RESERVED: &[&str] = &['+reserved.map(s=>JSON.stringify(s)).join(', ')+'];',
    'pub(super) const BODY_LIMIT: usize = '+Number(limit)+';',
    'pub const REQUEST_TIMEOUT_MS: u64 = '+defaults('requestTimeoutMs')+';',
    'pub const ATTEMPT_TIMEOUT_MS: u64 = '+defaults('attemptTimeoutMs')+';',''].join('\n');
}
