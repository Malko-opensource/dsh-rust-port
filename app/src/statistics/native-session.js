import {createSnapshotStore} from '../ported/packages/client/store/src/index.ts';
import {bindSnapshotSelector} from '../sidebar-snapshot.js';
import {createStatsPreferences} from '../client-modules/packages/experimental/client-ui-stats/src/client/stats-preferences.js';
import * as locales from '../client-modules/packages/experimental/client-ui-stats/src/client/locales.js';
import {EMPTY_STATS_SNAPSHOT} from './stats-snapshot-builder.js';
import {statisticsAssemblers} from './history.js';
import StatsView from './StatsView.svelte';

const preferences = new WeakMap();
export function statsTranslation(language) {
  const dictionary = locales[language] ?? locales.en;
  return (key, params) => (dictionary[key] ?? key).replace(/\{(\w+)\}/g,(token,name) =>
    params && Object.hasOwn(params,name) ? String(params[name]) : token);
}
export function nativeStatisticsSession(profile) {
  const tables=statisticsAssemblers(profile.scope);
  let shared=preferences.get(profile.modules);
  if (!shared) { shared=createStatsPreferences(); preferences.set(profile.modules,shared); }
  const usePreferences=bindSnapshotSelector(shared);
  let face;
  function close() { face?.cancel(); face=undefined; }
  function open({records,hasMore,prepare,consume,abandon,projection,image}) {
    close();
    const assembler=tables.create(), store=createSnapshotStore(EMPTY_STATS_SNAPSHOT);
    let active=true, pending, rebuild=true;
    function update(page,previous,append=false) {
      if (!active) return;
      try {
        if (rebuild || !previous.length) {
          assembler.replaceWindow(append ? [...previous,...page.records] : [...page.records,...previous],page.hasMore);
          assembler.activateTarget('stats');
        } else if (append) {
          for (const event of page.records) assembler.append(event);
        } else assembler.prepend(page.records,page.hasMore);
        assembler.flush();
        store.set(assembler.snapshot('stats') ?? EMPTY_STATS_SNAPSHOT);
        rebuild=false;
      } catch (error) {
        rebuild=true;
        throw error;
      }
    }
    update({records,hasMore},[]);
    const current={View:StatsView,update,
      useStats:bindSnapshotSelector(store),usePreferences,useProjection:projection,loadImage:image,
      setPreferences:patch=>shared.update(draft=>{Object.assign(draft,patch);}),
      loadOlder() {
        if (!active) return Promise.resolve('retry');
        if (!pending) pending=prepare(current).finally(()=>{pending=undefined;});
        return pending;
      },
      consumeOlder:()=>active && consume(current),
      cancel(){if(active){active=false;abandon(current);}},
    };
    face=current;
    return face;
  }
  return {open,close,dispose(){close();tables.dispose();}};
}
