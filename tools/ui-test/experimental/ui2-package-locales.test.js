// The replays keep each package's dictionaries pinned on the spec side, so a spec that also supplies its own
// translator (ui-commands service.client.spec.ts:427 passes the pinned dictionary as `translate`) never reads the
// shipped text. This compares what each product entry REGISTERS with the locale service against what the pinned entry
// registers: both `apply` functions run against a recording context (every other service is an inert stand-in), and
// the namespaces and their dictionaries, every language, must be equal.
import {expect,it} from 'vitest';
import * as commands from '../../../app/src/commands/index.js';
import * as modelSelection from '../../../app/src/model-selection/index.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as permissionPresets from '../../../app/src/permission-presets/index.js';
import * as messageFeedback from '../../../app/src/message-feedback/index.js';
import * as reference from '../../../app/src/reference/index.js';
import * as skill from '../../../app/src/skill/index.js';
import * as originalCommands from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-commands/src/client/index.ts';
import * as originalModelSelection from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-model-selection/src/client/index.ts';
import * as originalInputTrigger from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-input-trigger/src/client/index.ts';
import * as originalPermissionPresets from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-permission-presets/src/client/index.ts';
import * as originalMessageFeedback from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-message-feedback/src/client/index.ts';
import * as originalReference from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-reference/src/client/index.ts';
import * as originalSkill from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-skill/src/client/index.ts';

/** Apply one entry on a context that records locale.register and runs effects and injections; all else is inert. */
function registeredLocales(entry) {
  const registered={};
  const inert=()=>new Proxy(function(){},{
    get:(target,key)=>key==='then'||typeof key==='symbol'?undefined:key==='effect'?fn=>{if(typeof fn==='function') fn();return inert();}
      :key==='inject'?(deps,fn)=>{if(typeof fn==='function') fn(context);return inert();}:key==='locale'?locale:inert(),
    apply:()=>inert(),construct:()=>inert(),
  });
  const locale={register:(ns,dictionaries)=>{registered[ns]=dictionaries;return inert();},bind:()=>key=>key,
    t:key=>key,translate:key=>key};
  const context=inert();
  const apply=entry.apply ?? entry.default?.apply;
  try {apply(context);} catch {/* the stand-ins cannot carry every service; registrations made up to here count */}
  return JSON.parse(JSON.stringify(registered));
}

it.each([
  ['ui-commands',commands,originalCommands],['ui-model-selection',modelSelection,originalModelSelection],
  ['ui-input-trigger',inputTrigger,originalInputTrigger],['ui-permission-presets',permissionPresets,originalPermissionPresets],
  ['ui-message-feedback',messageFeedback,originalMessageFeedback],['ui-reference',reference,originalReference],
  ['ui-skill',skill,originalSkill],
])('%s registers the pinned dictionaries',(name,product,original)=>{
  const expected=registeredLocales(original);
  expect(Object.keys(expected).length).toBeGreaterThan(0);
  expect(registeredLocales(product)).toEqual(expected);
});
