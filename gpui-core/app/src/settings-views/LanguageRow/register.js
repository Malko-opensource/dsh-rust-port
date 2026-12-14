import LanguageRow from './LanguageRow.svelte';
import {createLanguageRowStore} from '../../ported/packages/client/locale/src/client/settings-store.ts';

export function registerLanguageRow(ctx, locale, namespace) {
  ctx.inject(['slots'], scope => {
    scope.effect(() => scope.slots.inject('settings.general.item', () => {
      const store = createLanguageRowStore();
      let bound;
      function sync() {
        if (!bound) return;
        const {active, locales, revision} = locale.getSnapshot();
        bound.sync(active, locales.map(({id, label}) => ({id, label})), revision);
      }

      const unregister = scope.slots.register({
        name: 'settings.general.item',
        id: 'language',
        order: 0,
        store,
        locale: namespace,
        inject(actions) {
          bound = actions;
          sync();
          return {setLocale: id => locale.setLocale(id)};
        },
      }, LanguageRow);
      const unsubscribe = locale.subscribe(sync);
      return () => {
        unsubscribe();
        return unregister();
      };
    }), 'locale: language row');
  });
}
