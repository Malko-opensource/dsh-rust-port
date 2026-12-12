<!-- Port of client-ui-connectors/src/client/ServerDetail.tsx: a custom MCP server's page with its form, test, and removal. -->
<script module>
  function probeText(probe, t) {
    switch (probe.status) {
      case 'running': return t('custom.probing');
      case 'passed': return t('custom.probePassed', { count: String(probe.tools) });
      case 'failed': return t('custom.probeFailed', { message: probe.message });
    }
  }
</script>
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Input from '../../primitives/Input.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import RiskConfirmation from '../../primitives/RiskConfirmation.svelte';
  // tools/ui-primitive-adapters.json: SegmentedControl is ported in app/src/statistics.
  import SegmentedControl from '../../statistics/SegmentedControl.svelte';
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import ServerRows from './ServerRows.svelte';
  import ServerArgs from './ServerArgs.svelte';
  import { validateDraft } from './server-form.js';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/CustomServers.module.css';
  let { initial, status, entry, taken, saving, t, account, probe, onProbe, onDelete, onSave } = $props();
  // The page is keyed by its server; a new `initial` only arrives with a new page, as with React's useState.
  let draft = $state.raw(untrack(() => initial));
  let submitted = $state(false);
  let confirming = $state(false);
  let acknowledged = $state(false);
  let removing = $state(false);
  const isNew = $derived(status === undefined);
  const problems = $derived(validateDraft(draft, taken, entry));
  const changed = $derived(JSON.stringify(draft) !== JSON.stringify(initial));
  const set = change => { draft = { ...draft, ...change }; };
  function submit() {
    submitted = true;
    if (problems.length > 0) return;
    if (draft.transport === 'stdio' && status?.state !== 'off') {
      acknowledged = false;
      confirming = true;
      return;
    }
    onSave(draft);
  }
</script>
{#snippet field(label, value, onChange, extra = {})}<label class={css.field}><span class={css.label}>{t(label)}</span><Input {value} oninput={(event) => { onChange(event.target.value); }} {...extra} /></label>{/snippet}
{#snippet removeFooter()}<Button variant="ghost" onClick={() => { removing = false; }}>{t('form.cancel')}</Button><Button variant="primary" data-modal-autofocus={true} onClick={() => { removing = false; onDelete(); }}>{t('custom.remove')}</Button>{/snippet}
<div class={css.detail} data-custom-server-page={isNew ? '' : initial.name}><h3 class={css.detailTitle}>{isNew ? t('form.addTitle') : t('form.editTitle', { name: initial.name })}</h3>{#if status?.state === 'failed'}<p class={css.failure}>{t('custom.failed', { message: status.error })}</p>{/if}{#if account != null}<FactoryOutlet request={account} />{/if}<div class={css.form}>{@render field('form.name', draft.name, (name) => { set({ name }); }, { disabled: !isNew })}<div class={css.field}><span class={css.label}>{t('form.transport')}</span><SegmentedControl id="connectors-server-transport" className={css.segments} label={t('form.transport')} value={draft.transport} options={[{ value: 'stdio', label: t('form.stdio') }, { value: 'streamable-http', label: t('form.remote') }]} onChange={(transport) => { set({ transport }); }} /></div>{#if draft.transport === 'stdio'}{@render field('form.command', draft.command, (command) => { set({ command }); })}<ServerArgs args={draft.args} {t} onChange={(args) => { set({ args }); }} /><ServerRows label={t('form.env')} addLabel={t('form.addEnv')} rows={draft.env} {t} onChange={(env) => { set({ env }); }} />{@render field('form.cwd', draft.cwd, (cwd) => { set({ cwd }); })}{:else}{@render field('form.url', draft.url, (url) => { set({ url }); }, { placeholder: t('form.urlPlaceholder') })}<div class={css.field}><span class={css.label}>{t('form.auth')}</span><SegmentedControl id="connectors-server-auth" className={css.segments} label={t('form.auth')} value={draft.auth} options={[{ value: 'none', label: t('form.authNone') }, { value: 'token', label: t('form.authToken') }, { value: 'oauth', label: t('form.authOAuth') }]} onChange={(auth) => { set({ auth }); }} /></div>{#if draft.auth === 'token'}{@render field('form.token', draft.token, (token) => { set({ token }); }, { type: 'password', ...(draft.tokenRef === undefined ? {} : { placeholder: t('form.storedSecret') }) })}{/if}{#if draft.auth === 'oauth'}{@render field('form.clientId', draft.clientId, (clientId) => { set({ clientId }); })}{@render field('form.scope', draft.scope, (scope) => { set({ scope }); })}{/if}<ServerRows label={t('form.headers')} addLabel={t('form.addHeader')} rows={draft.headers} {t} onChange={(headers) => { set({ headers }); }} />{/if}{#if submitted && problems.length > 0}<ul class={css.problems} role="alert">{#each problems as problem (problem)}<li>{t('problem.' + problem)}</li>{/each}</ul>{/if}</div><div class={css.footer}>{#if onDelete !== undefined}<Button variant="ghost" onClick={() => { removing = true; }}>{t('custom.remove')}</Button>{/if}<div class={css.footerEnd}>{#if probe !== undefined}<span class={css.probe}>{probeText(probe, t)}</span>{/if}{#if onProbe !== undefined}<Button variant="outline" disabled={changed || probe?.status === 'running'} onClick={onProbe}>{t('custom.probe')}</Button>{/if}<Button variant="primary" disabled={saving} onClick={submit}>{t('form.save')}</Button></div></div><RiskConfirmation open={confirming} title={t('stdio.title')} description={t('stdio.body', { command: draft.command.trim() })} acknowledgeLabel={t('stdio.acknowledge')} cancelLabel={t('form.cancel')} closeLabel={t('close')} confirmLabel={t('stdio.confirm')} {acknowledged} onAcknowledgedChange={(value) => { acknowledged = value; }} onCancel={() => { confirming = false; }} onConfirm={() => { confirming = false; onSave(draft); }} />{#if onDelete !== undefined && removing}<Modal open title={t('custom.removeTitle', { name: initial.name })} closeLabel={t('close')} onClose={() => { removing = false; }} footer={removeFooter}><p>{t('custom.removeBody')}</p></Modal>{/if}</div>
