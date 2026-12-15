import assert from 'node:assert/strict';
import {pinnedCommonJs} from './reference-ts.mjs';
import {presentationPath} from './desktop-update-presentation.mjs';
import {localePath} from './desktop-locale.mjs';

export function compareUpdatePresentation(manifest, run) {
  const load=pinnedCommonJs(manifest,new Map());
  const reference=load(presentationPath),locale=load(localePath);
  const states=['idle','checking','available','downloading','verifying','installing','ready','error'].map(phase=>({phase}));
  for(const percent of [-2.1,0,96.8,102.7]) states.push({phase:'downloading',percent,version:''});
  const messages=['normal','ERR_CONNECTION_CLOSED','ERR_CONNECTION_RESET','ERR_INTERNET_DISCONNECTED','ERR_NAME_NOT_RESOLVED',
    '작업ETIMEDOUT중','prefix_ETIMEDOUT','ETIMEDOUT_2','🔔ETIMEDOUT!','notetimedout'];
  for(const operation of [undefined,'configuration','check','download','install']) {
    for(const message of messages) states.push({phase:'error',failedOperation:operation,message,technicalDetails:'shell-private'});
    for(const downloadFailure of ['space','permission','busy']) states.push({phase:'error',failedOperation:operation,downloadFailure,message:'ETIMEDOUT'});
    for(const preparationFailure of ['tasks-changed','tasks-unavailable','fullscreen-timeout','stop-failed'])
      states.push({phase:'error',failedOperation:operation,preparationFailure,downloadFailure:'space',message:'ETIMEDOUT'});
  }
  const ids=Object.keys(locale).filter(key=>locale[key]&&typeof locale[key]==='object'&&'updateCheckFailed' in locale[key]);
  assert.ok(ids.length>1);
  const results=run({states,languages:ids});
  const expected=states.map(state=>({presentation:reference.presentDesktopUpdate(state),
    summaries:ids.map(id=>reference.desktopUpdateErrorSummary(state,locale[id]))}));
  assert.deepEqual(results,expected);
  return {states:states.length,languages:ids.length};
}
