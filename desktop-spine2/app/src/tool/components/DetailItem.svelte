<!-- Port of DetailItem (packages/client/ui-tool/src/client/tool/components/ToolDetails.tsx:44-109): one recorded entity,
     receipt, or collapsible group of related values. Fields are positional: the original keys them by the translated label,
     which React tolerates when two keys translate alike (ownerId and Owner); a Svelte keyed each would throw. -->
<script>
  import Self from './DetailItem.svelte';
  import CodeBlock from '../../primitives/CodeBlock.svelte';
  import MarkdownText from '../../primitives/MarkdownText.svelte';
  import {IconCheckOutlineRegular, IconChevronRightOutlineRegular, IconPlayOutlineRegular}
    from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {codeToolbarLabels, markdownLabels} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/primitive-labels.js';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ToolDetails.module.css';
  let {item, t, onOpenFile} = $props();
  const status = $derived(item.status);
  function open() {
    const location = item.location;
    if (location !== undefined) onOpenFile(location.path, location.line === undefined ? undefined : {line:location.line});
  }
</script>
<li class={css.item} data-change={item.change?.value}>{#if item.title !== undefined}<div class={css.heading}
  data-has-status={status !== undefined || undefined}>{#if status !== undefined}<span class={css.status} role="img"
  aria-label={item.change?.label ?? status.label}>{#if item.change?.value === 'added'}+{:else if item.change?.value === 'removed'}−{:else if status.value === 'completed'}<IconCheckOutlineRegular
  size={14} />{:else if status.value === 'in_progress'}<IconPlayOutlineRegular size={14} />{:else}<span class={css.pending}></span>{/if}</span>{/if}{#if item.location !== undefined && onOpenFile !== undefined}<button
  class={css.path} type="button" onclick={open}>{item.title}</button>{:else}<span class={css.text}>{item.title}</span>{/if}{#if item.badge !== undefined}<span
  class={css.badge} data-tone={item.badge.tone}>{item.badge.label}</span>{/if}{#if status !== undefined}<span class={css.statusText}>{#if item.previousStatus !== undefined}<span
  class={css.previous}>{item.previousStatus}</span><span>{' → '}</span>{/if}<span>{status.label}</span>{#if item.change?.value === 'updated' && item.previousStatus === undefined}<span>{' · '}{item.change.label}</span>{/if}</span>{/if}</div>{/if}{#if item.subtitle !== undefined}<div
  class={css.subtitle}>{item.subtitle}</div>{/if}{#if item.description !== undefined}<p class={css.description}>{item.description}</p>{/if}{#if item.fields.length > 0}<dl
  class={css.fields}>{#each item.fields as field}<div class={css.field}><dt>{field.label}</dt><dd>{field.value}</dd></div>{/each}</dl>{/if}{#if item.lines !== undefined}<ul
  class={css.lines}>{#each item.lines as line}<li>{line}</li>{/each}</ul>{/if}{#if item.markdown !== undefined}<div class={css.prose}><MarkdownText
  text={item.markdown} labels={markdownLabels(t)} /></div>{/if}{#if item.code !== undefined}<CodeBlock toolbarLabels={codeToolbarLabels(t)}
  className={css.code} code={item.code.text} lang={item.code.language} copyLabel={t('copy')} copiedLabel={t('copied')} />{/if}{#each item.groups ?? [] as group}<details
  class={css.group}><summary><IconChevronRightOutlineRegular /><span>{group.label}</span></summary><ul class={css.list}>{#each group.items as child}<Self
  item={child} {t} {onOpenFile} />{/each}</ul></details>{/each}</li>
