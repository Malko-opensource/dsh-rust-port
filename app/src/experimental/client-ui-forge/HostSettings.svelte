<!-- Port of client-ui-forge/src/client/HostSettings.tsx: a provider row's page with the hosts it serves and their sign-in state. -->
<script module>
  const FORGES = {
    github: { noun: 'noun.pullRequest', cli: 'gh', example: 'github.example.com', taken: 'hosts.taken.gitlab' },
    gitlab: { noun: 'noun.mergeRequest', cli: 'glab', example: 'gitlab.example.com', taken: 'hosts.taken.github' },
  };
  const STATES = {
    ready: { dot: 'done', key: 'hosts.state.ready' },
    unauthenticated: { dot: 'warning', key: 'hosts.state.unauthenticated' },
    unavailable: { dot: 'error', key: 'hosts.state.unavailable' },
    checking: { dot: 'ongoing', key: 'hosts.state.checking' },
  };
  const CHECKING = { state: 'checking' };
  function problemText(problem, forge, t) {
    switch (problem.kind) {
      case 'invalid': return t('hosts.invalid', { example: FORGES[forge].example });
      case 'duplicate': return t('hosts.duplicate', { host: problem.host });
      case 'taken': return t(FORGES[forge].taken, { host: problem.host });
      default: throw new Error(`Unexpected HostProblem: ${JSON.stringify(problem)}`);
    }
  }
</script>
<script>
  import { textChange } from '../shared/text-change.js';
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import SettingsForm from '../../primitives/SettingsForm.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconRefreshOutlineRegular, IconTrashOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { rowFormLabels } from '../../client-modules/packages/experimental/client-ui-forge/src/client/row-form-labels.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/HostSettings.module.css';
  let props = $props();
  const t = $derived(props.t);
  const forge = $derived(props.forge);
  const view = $derived(props.view);
  // React mints two ids; Svelte allows one $props.id() per component, so the message id derives from it.
  const labelId = $props.id();
  const messageId = `${labelId}x1`;
  const state = $derived(props.useHostForm(value => value));
  const signIn = $derived(props.useSignIn(value => value));
  let text = $state('');
  let problem = $state.raw(undefined);
  const shown = $derived(view === 'page' && state.available);
  const savedKey = $derived(state.saved.join('\n'));
  // Reruns only when the page shows or the saved hosts change; the latest list and check are read untracked.
  $effect(() => {
    if (!shown) return;
    void savedKey;
    return untrack(() => {
      const again = () => { props.checkSignIn(state.saved, false); };
      again();
      window.addEventListener('focus', again);
      return () => { window.removeEventListener('focus', again); };
    });
  });
  const disabled = $derived(!state.writable || state.saving);
  const add = () => {
    const refused = props.add(text);
    problem = refused;
    if (refused === undefined) text = '';
  };
  // Reports as React's onChange does, on input and on a scripted change event alike.
  const hostChange = textChange((event) => { text = event.target.value; problem = undefined; });
</script>
{#snippet hostRow(host, rowSignIn, removable)}{@const command = rowSignIn?.state === 'unauthenticated' ? rowSignIn.signIn?.command : undefined}{@const reason = rowSignIn !== undefined && rowSignIn.state !== 'checking' && rowSignIn.state !== 'ready' && command === undefined ? rowSignIn.message : null}<li class={css.host} data-forge-host={host}><div class={css.row}><span class={css.name}>{host}</span>{#if rowSignIn === undefined}<span class={css.unsaved}>{t('hosts.state.unsaved')}</span>{:else}<span class={css.state} data-state={rowSignIn.state}><StateDot state={STATES[rowSignIn.state].dot} />{t(STATES[rowSignIn.state].key)}</span>{/if}<Tooltip label={removable ? t('hosts.remove', { host }) : t('hosts.keepOne')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('hosts.remove', { host })} aria-disabled={removable ? undefined : 'true'} {disabled} use:attach {...events({ onclick: () => { if (removable) props.remove(host); } })}><IconTrashOutlineRegular size={14} /></button>{/snippet}</Tooltip></div>{#if command !== undefined}<div class={css.command}><code class={css.commandText}>{command}</code><Button size="sm" aria-label={t('signin.copy')} onClick={() => { props.copyCommand(command); }}>{t('signin.copyShort')}</Button></div>{/if}{#if reason !== null && reason !== '' && reason !== undefined}<p class={css.reason}>{reason}</p>{/if}</li>{/snippet}
{#snippet body()}<div class={css.field}><div class={css.head}><span class={css.label} id={labelId}>{t('hosts.title')}</span><Tooltip label={t('hosts.recheck')} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.iconButton} aria-label={t('hosts.recheck')} use:attach {...events({ onclick: () => { props.checkSignIn(state.saved, true); } })}><IconRefreshOutlineRegular size={14} /></button>{/snippet}</Tooltip></div><ul class={css.hosts} aria-labelledby={labelId}>{#each state.draft as host (host)}{@render hostRow(host, state.saved.includes(host) ? signIn.get(host) ?? CHECKING : undefined, state.draft.length > 1)}{/each}</ul><div class={css.addRow}><input class={css.input} type="text" value={text} defaultValue={text} placeholder={FORGES[forge].example} aria-label={t('hosts.addLabel')} aria-invalid={problem === undefined ? undefined : 'true'} aria-describedby={messageId} {disabled} autocomplete="off" autocapitalize="none" spellcheck="false" {@attach hostChange} onkeydown={(event) => {
  if (event.key !== 'Enter' || event.isComposing) return;
  event.preventDefault();
  add();
}} /><Button variant="outline" className={css.add} disabled={disabled || text.trim() === ''} onClick={add}>{t('hosts.add')}</Button></div>{#if problem === undefined}<p id={messageId} class={css.hint}>{t('hosts.hint', { noun: t(FORGES[forge].noun), cli: FORGES[forge].cli })}</p>{:else}<p id={messageId} class={css.invalid} role="alert">{problemText(problem, forge, t)}</p>{/if}</div>{/snippet}
{#if view === 'summary'}{t('hosts.title')}{:else}<SettingsForm labels={rowFormLabels(t, 'hosts.unavailable')} {state} onSave={props.save} onDiscard={props.discard} children={body} />{/if}
