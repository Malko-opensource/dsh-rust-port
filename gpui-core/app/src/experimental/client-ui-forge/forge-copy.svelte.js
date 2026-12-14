// Port of client-ui-forge/src/client/forge-copy.ts: copy of one changes view that names the change request's code host
// and what the host calls a change request. `useForgeCopy` becomes `createForgeCopy`, called during component
// initialization with a getter of its three arguments; `forgeCopyOf` is the plain computation.
import { rendered } from '../shared/rendered.svelte.js';

/**
 * Read the host name of a web URL.
 * @param {string} url - web URL.
 * @returns {string} the host as written, or the whole URL when it names none.
 */
function hostOf(url) {
  return /^[a-z][a-z\d+.-]*:\/\/([^/?#]+)/i.exec(url)?.[1] ?? url;
}

/**
 * The `forge` parameter: the provider's own name, else the host name of the change request's URL, else nothing.
 * @param {string | null} url - web URL of the change request, or null for local changes.
 * @param {{label: string} | null} forge - how the change request's provider names itself, or null without one.
 * @returns {string} the name.
 */
export function forgeLabelOf(url, forge) {
  return forge?.label ?? (url === null ? '' : hostOf(url));
}

/**
 * The `noun` parameter: the provider's word for a change request, else the pull request word.
 * @param {Function} translate - forge panel copy.
 * @param {{changeRequestNoun?: string} | null} forge - the provider's description, or null.
 * @returns {string} the word.
 */
export function forgeNounOf(translate, forge) {
  return translate(forge?.changeRequestNoun === 'merge-request' ? 'noun.mergeRequest' : 'noun.pullRequest');
}

/**
 * Copy with the `forge` and `noun` parameters, which the caller's parameters override, and those parameters.
 * @param {Function} translate - forge panel copy.
 * @param {string} label - the `forge` parameter.
 * @param {string} noun - the `noun` parameter.
 * @returns {{t: Function, host: {forge: string, noun: string}}} the copy and the parameters.
 */
export function forgeCopyOf(translate, label, noun) {
  const host = { forge: label, noun };
  return { t: (key, params) => translate(key, { ...host, ...params }), host };
}

/**
 * Give every string of a changes view the code host's name as `forge` and its word for a change request as `noun`.
 * As the original's memo, a new copy only when the translation, the name, or the word changes.
 * @param {() => [Function, string | null, object | null]} args - the translation, the change request's URL, and the
 *   provider's description.
 * @returns {{readonly current: {t: Function, host: object}}} as the last flush shows it (rendered.svelte.js).
 */
export function createForgeCopy(args) {
  const translate = $derived(args()[0]);
  const label = $derived(forgeLabelOf(args()[1], args()[2]));
  const noun = $derived(forgeNounOf(translate, args()[2]));
  const copy = $derived(forgeCopyOf(translate, label, noun));
  return rendered(() => copy);
}
