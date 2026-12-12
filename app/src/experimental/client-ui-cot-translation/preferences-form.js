// Port of client-ui-cot-translation/src/client/preferences-form.ts (with the two validation constants of
// src/preferences.ts it reads): staged translation preferences using the shared Plugins form model.
import { SettingsFormModel, settingsTextField } from '../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts';

/** Language preference accepted by both Host configuration and browser drafts. */
export const LANGUAGE_PREFERENCE_PATTERN = /^(?:auto|[a-zA-Z]{2,8}(?:-[a-zA-Z0-9]{1,8})*)$/;

/** Explicit provider choices accepted by Host configuration and browser drafts. */
export const PROVIDER_PREFERENCES = ['bing', 'google', 'deepseek-account', 'deepseek-official'];

/** Stages provider and language edits until the reader saves them. */
export class TranslationPreferencesForm {
  form;
  state;

  /** @param scope - Host-backed configuration form for this plugin. */
  constructor(scope) {
    this.form = new SettingsFormModel(scope, [{
      ...settingsTextField('provider'),
      parse: (text) => {
        const provider = text.trim();
        return provider === '' ? { kind: 'clear' }
          : PROVIDER_PREFERENCES.some(choice => choice === provider) ? { kind: 'set', value: provider } : undefined;
      },
    }, {
      ...settingsTextField('targetLanguage'),
      parse: text => LANGUAGE_PREFERENCE_PATTERN.test(text.trim())
        ? { kind: 'set', value: text.trim() } : undefined,
    }]);
    this.state = this.form.bind(() => ({ ...this.form.shell(), provider: this.form.field('provider'),
      targetLanguage: this.form.field('targetLanguage') }));
  }

  /** Build the registration face: draft observable and shared edit/save actions. */
  inject() { return { hooks: { translationForm: this.state }, ...this.form.actions() }; }
  /** Release the accepted-preference subscription. */
  dispose() { this.form.dispose(); }
}
