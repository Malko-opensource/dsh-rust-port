export const desktopWelcomeRuntimeSources = [
  "apps/desktop/src/welcome-api.ts",
  "apps/desktop/src/welcome-backend.ts",
  "apps/desktop/src/account-backend.ts",
  "packages/credentials/credentials-local/src/index.ts",
  "packages/credentials/credentials/src/index.ts",
  "packages/api/settings-controller/src/credentials.ts",
  "packages/account/deepseek-account/src/index.ts",
  "packages/account/deepseek-account/src/protocol.ts",
  "packages/llm/llm/src/index.ts",
  "packages/llm/llm-deepseek-api-key/src/index.ts",
  "packages/llm/llm-deepseek-api-key/src/config.ts",
  "packages/llm/llm-deepseek-account/src/index.ts",
  "packages/llm/llm-pi-ai/src/index.ts",
  "packages/llm/llm-pi-ai/src/registry.ts",
  "packages/llm/llm-pi-ai/src/provider-row.ts",
  "packages/api/settings-controller/src/index.ts",
  "packages/client/product-analytics/src/index.ts",
  "packages/bundle/base/cordis.patch.yml",
  "packages/bundle/web-app/cordis.patch.yml"
];
export const desktopWelcomeRuntimeTarget='runtime/src/desktop_welcome/contract.rs';
export function desktopWelcomeRuntimeContract(sources) {
  const [api,backend,accountClient,local,grammar,controller,account,protocol,llm,official,officialConfig,accountProvider,pi,registry,row,settings,analytics,base,web]=
    desktopWelcomeRuntimeSources.map(p=>sources.get(p).toString());
  const need=(yes,key)=>{if(!yes)throw Error('Unsupported desktop welcome '+key);};
  const keep=(s,...parts)=>parts.forEach(v=>need(s.includes(v),v));
  const capture=(s,re)=>{const result=re.exec(s);need(result,re.source);return result[1];};
  keep(api,'!authentication.loggedIn && !authentication.hasApiKey');
  keep(backend,'Object.assign(states, batch)','new Set([...(ref === undefined ? [] : [ref]), ...refs])',
    "value.configured === true","states[ref].writable === true","record(value) ? value[key] : undefined","account.state()).status === 'credential-stored'",
    'if (!/^[\\x21-\\x7e]+$/.test(apiKey)) return { ok: false }');
  keep(accountClient,"state: () => call('getState')",'validateBrowserDestination(value.links.usageUrl)');
  keep(account,"record.kind !== 'grant' || !grant.safeParse(record.payload).success","record === undefined ? 'signed-out' : 'credential-stored'",
    'token: z.string().min(1), issuer: z.url()', "static inject = ['credentials', 'authorization']");
  keep(account,'if (parsed.data.issuer === this.origin) return','await this.ctx.credentials.deleteRecord(KEY)');
  keep(protocol,"allowLoopbackHttp && loopback && url.protocol === 'http:'");
  keep(grammar,'/^[A-Za-z_][A-Za-z0-9_]*$/','/^[a-z][a-z0-9-]*$/');
  keep(local,'await this.reconcileFromDisk()\n        const existing = this.values.get(ref)', 'withFileLock(this.spec.filename', "document.setIn(['refs', ref], value)",
    'writeFileAtomic(this.spec.filename, nextText, { mode: 0o600, dirMode: 0o700 })',
    'this.values.get(ref)',"getFrom(ref, ['process'])","getFrom(ref, ['project-env', 'user-env'])",'if (!isENOENT(error)) throw error');
  keep(controller,'Promise.all(branded.map','configured: info.configured','writable: info.writable');
  keep(llm,'[...this.directory.values()].map(detachDirectoryEntry)');
  keep(official,'settingsNs, settingsPath: []');keep(accountProvider,'settingsPath: []');
  keep(pi,"settingsPath: ['providers', provider]","settingsNs: row, settingsPath: []");
  keep(registry,'of rows.before','of own','of rows.after');keep(row,"export const inject = ['piAiProviders']");
  keep(settings,'settings.describe({ redactSecrets: true })');keep(analytics,'this.active && this.config.enabled.get()');
  keep(base,"name: '@deepseek-ai/dsh-credentials-local'","name: '@deepseek-ai/dsh-llm-pi-ai'","- id: llm-deepseek");
  keep(web,"name: '@deepseek-ai/dsh-api-settings-controller'","- id: locale","- id: ui-theme");
  const n=(key,v)=>'pub(super) const '+key+': usize = '+v+';';
  const t=(key,v)=>'pub(super) const '+key+': &str = '+JSON.stringify(v)+';';
  const batch=capture(backend,/offset \+= (\d+)/);
  need(batch===capture(controller,/MAX_DESCRIBE_REFS = (\d+)/),'credential batch size');
  return ['// Generated from the pinned welcome decision and its Host owners.',n('BATCH',batch),
    n('VERSION',capture(local,/DOCUMENT_VERSION = (\d+)/)),
    n('WAIT_MS',capture(local,/DOCUMENT_LOCK_WAIT_MS = ([\d_]+)/).replaceAll('_','')),
    t('FILENAME',capture(local,/CREDENTIALS_FILENAME = '([^']+)'/)),
    t('ACCOUNT_KEY',capture(account,/const KEY = credentialKey\('([^']+)',/ )+'/'+capture(account,/const KEY = credentialKey\('[^']+', '([^']+)'/)),
    t('OFFICIAL_NS',capture(backend,/item.ns === '([^']+)'/)),
    t('OFFICIAL_REF',capture(officialConfig,/role\('credential-ref'\).default\('([^']+)'/)),
    t('PLATFORM_ORIGIN',capture(account,/platformOrigin: Schema.string\(\).default\('([^']+)'/)),
    ...[...backend.matchAll(/throw new Error\('(desktop welcome: [^']+)'\)/g)].map(m=>m[1])
      .filter((v,i,all)=>all.indexOf(v)===i && !v.endsWith('Web request failed')).map(v=>t(v.slice(17).replaceAll(/[^a-zA-Z0-9]+/g,'_').toUpperCase(),v)),''].join('\n');
}

