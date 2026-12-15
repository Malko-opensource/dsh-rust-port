// Port of client-ui-forge/src/client/worktree-settings-form.ts and host-settings-form.ts: the staged worktree row
// settings and the staged host list of a provider row, using the shared Plugins form model.
import { SettingsFormModel } from '../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts';

/** Stages the retain switch until the reader saves it; the draft text is `true` or `false`. */
export class WorktreeSettingsForm {
  form;
  state;

  /** @param scope - Host-backed configuration form of the worktree row. */
  constructor(scope) {
    this.form = new SettingsFormModel(scope, [{
      field: 'retainOnArchive',
      format: value => value === true ? 'true' : 'false',
      parse: text => text === 'true' ? { kind: 'set', value: true } : text === 'false' ? { kind: 'set', value: false } : undefined,
    }]);
    this.state = this.form.bind(() => ({ ...this.form.shell(), retainOnArchive: this.form.field('retainOnArchive') }));
  }

  /** The registration face for the row page: draft observable and shared edit/save actions. */
  inject() { return { hooks: { worktreeForm: this.state }, ...this.form.actions() }; }
  /** Release the accepted-value subscription. */
  dispose() { this.form.dispose(); }
}

/**
 * A host name with an optional port. The providers' Config holds the same rule and decides what a save stores; this
 * copy only answers before a save.
 */
const HOST = /^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)*(:\d+)?$/i;

/** A URL with a scheme, of which a typed host keeps only the authority. */
const URL_FORM = /^[a-z][a-z0-9+.-]*:\/\//i;

/**
 * Read the host a reader typed: a URL gives its host and port, any other text is taken as written, in lowercase.
 * @param {string} text - what the reader typed.
 * @returns {string} the lowercase host, which may still be malformed.
 */
export function typedHost(text) {
  const trimmed = text.trim();
  const host = URL_FORM.test(trimmed) && URL.canParse(trimmed) ? new URL(trimmed).host : trimmed;
  return host.toLowerCase();
}

function listed(text) {
  return text.split('\n').filter(host => host !== '');
}

/** Stages additions and removals of a provider's hosts until the reader saves them as one list. */
export class HostSettingsForm {
  scope;
  taken;
  form;
  state;

  /**
   * @param scope - Host-backed configuration form of the provider row.
   * @param {() => readonly string[]} taken - hosts the other providers serve now, which this row cannot add.
   */
  constructor(scope, taken) {
    this.scope = scope;
    this.taken = taken;
    this.form = new SettingsFormModel(scope, [{
      field: 'hosts',
      format: value => (value ?? []).join('\n'),
      // `remove` keeps the last host, so every staged text lists at least one.
      parse: text => ({ kind: 'set', value: listed(text) }),
    }]);
    this.state = this.form.bind(() => ({
      ...this.form.shell(), saved: this.scope.getSnapshot().value?.hosts ?? [], draft: listed(this.form.field('hosts').text),
    }));
  }

  /** The registration face for the row page: the list observable with the add, remove, save, and discard actions. */
  inject() {
    const { edit, save, discard } = this.form.actions();
    const stage = (hosts) => { edit('hosts', hosts.join('\n')); };
    return {
      hooks: { hostForm: this.state },
      add: (text) => {
        const host = typedHost(text);
        if (host === '') return undefined;
        if (!HOST.test(host)) return { kind: 'invalid' };
        const { draft } = this.state.getSnapshot();
        if (draft.some(other => other.toLowerCase() === host)) return { kind: 'duplicate', host };
        if (this.taken().some(other => other.toLowerCase() === host)) return { kind: 'taken', host };
        stage([...draft, host]);
        return undefined;
      },
      remove: (host) => {
        const { draft } = this.state.getSnapshot();
        if (draft.length > 1) stage(draft.filter(other => other !== host));
      },
      save,
      discard,
    };
  }

  /** Release the accepted-value subscription. */
  dispose() { this.form.dispose(); }
}
