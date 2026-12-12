<script>
import {addRule} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {defaultRules} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {isDefaultRules} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {removeRule} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {setRuleEnabled} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {primaryClick} from "../primitives/control-dom.js";
import clsx from "clsx";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconRefreshOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconCloseOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPlusOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconTrashOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { rules, respectGitignore, onRespectGitignore, trigger, onChange, onClose, t }=$props();
const instanceId=$props.id();
const title=instanceId+"-title";
const error=instanceId+"-error";
let text = $state.raw(untrack(() => ''));
function setText(next){text=typeof next==="function"?next(text):next;}
let invalid = $state.raw(untrack(() => undefined));
function setInvalid(next){invalid=typeof next==="function"?next(invalid):next;}
const add = popupRef(untrack(() => null));
let keepFocus = $derived(() => { add.current?.focus(); });
</script>
<section class={css.settings} role={"dialog"} aria-labelledby={title} tabindex="-1" data-files-search-settings={true} onkeydown={(event) => {
            if (event.key !== 'Escape' || event.isComposing)
                return;
            event.preventDefault();
            event.stopPropagation();
            onClose(true);
        }} onfocusout={(event) => {
            const next = event.relatedTarget;
            if (event.currentTarget.contains(next) || trigger.current?.contains(next) === true)
                return;
            onClose(false);
        }}><div class={css.settingsHeader}><span id={title} class={css.settingsTitle}>{t('settings.title')}</span>{#if !isDefaultRules(rules)}<Tooltip label={t('settings.restore')} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('settings.restore')} data-files-settings-restore={true} use:attach {...anchorEvents({"onclick": primaryClick(() => {
                keepFocus();
                onChange(defaultRules());
            })})}><IconRefreshOutlineRegular></IconRefreshOutlineRegular></button>{/snippet}</Tooltip>{/if}<Tooltip label={t('settings.close')} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('settings.close')} use:attach {...anchorEvents({"onclick": primaryClick(() => { onClose(true); })})}><IconCloseOutlineRegular></IconCloseOutlineRegular></button>{/snippet}</Tooltip></div><p class={css.settingsDescription}>{t('settings.description')}</p><div class={clsx(css.rule, css.settingsOption)}><label class={css.ruleLabel}><input type={"checkbox"} class={css.ruleCheck} checked={respectGitignore} data-files-respect-gitignore={true} onchange={(event) => { onRespectGitignore(event.target.checked); }}><span class={css.ruleName}>{t('settings.respectGitignore')}</span></label></div><div class={clsx(css.rule, css.addRule)}><IconPlusOutlineRegular className={css.icon}></IconPlusOutlineRegular><input bind:this={add.current} class={css.ruleInput} type={"text"} value={text} placeholder={t('settings.add')} aria-label={t('settings.add')} aria-invalid={invalid !== undefined} aria-describedby={invalid === undefined ? undefined : error} autocomplete={"off"} spellcheck={false} {@attach node => { node.focus(); }} oninput={(event) => { setText(event.target.value);
            setInvalid(undefined);
        }} onkeydown={(event) => {
            if (event.key !== 'Enter' || event.isComposing)
                return;
            event.preventDefault();
            const added = addRule(rules, text);
            if (added.kind === 'invalid') {
                setInvalid(added.reason);
                return;
            }
            onChange(added.rules);
            setText('');
        }}></div>{#if invalid !== undefined}<p id={error} class={css.settingsError} role={"alert"}>{t(`settings.invalid.${invalid}`)}</p>{/if}<ul class={css.rules}>{#each rules as rule (rule.path)}<li class={clsx(css.rule, !rule.enabled && css.ruleOff)} data-files-rule={rule.path}><label class={css.ruleLabel}><input type={"checkbox"} class={css.ruleCheck} checked={rule.enabled} aria-label={t('settings.toggle', { path: rule.path })} onchange={(event) => { onChange(setRuleEnabled(rules, rule.path, event.target.checked)); }}><span class={css.ruleName}>{rule.path}</span></label><Tooltip label={t('settings.remove', { path: rule.path })} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('settings.remove', { path: rule.path })} use:attach {...anchorEvents({"onclick": primaryClick(() => {
                keepFocus();
                onChange(removeRule(rules, rule.path));
            })})}><IconTrashOutlineRegular></IconTrashOutlineRegular></button>{/snippet}</Tooltip></li>{/each}</ul></section>
