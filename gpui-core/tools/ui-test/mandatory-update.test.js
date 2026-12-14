import {expect, it, vi} from 'vitest';
import MandatoryUpdate from '../../app/src/MandatoryUpdate.svelte';
import {mountComponent} from './mount.svelte.js';

const {invoke} = vi.hoisted(() => ({invoke: vi.fn()}));
vi.mock('@tauri-apps/api/core', () => ({invoke}));

it.runIf(process.platform === 'win32')('renders the owned status and invokes only actions with the selected version', async () => {
  const messages = {
    mandatoryTitle:'Update to continue', mandatoryDetail:'Update this version', mandatoryRefresh:'Check again',
    mandatoryVersion:'New version: {version}', mandatoryPage:'Visit download page', mandatoryCopy:'Copy link',
    mandatoryPageFailed:'Could not open the page', mandatoryAddress:'Download link',
    updateDownload:'Download', updateDownloading:'Downloading', mandatoryReady:'Update ready',
    installAndRestart:'Install and restart',
  };
  const initial = {locale:{id:'en', messages},
    policy:{blocking:true,page:'https://example.invalid/update'},
    update:{phase:'available',version:'2.0.0'}};
  invoke.mockImplementation(async (command, params) => {
    if(command==='mandatory_update_status') return initial;
    if(params.action==='page') throw Error('default browser unavailable');
  });
  const root=document.body.appendChild(document.createElement('div'));
  const previousLanguage=document.documentElement.lang;
  const previousTitle=document.title;
  const view=mountComponent(MandatoryUpdate,root,{});
  const button=name=>[...root.querySelectorAll('button')].find(button=>button.textContent===name);
  try {
    await expect.poll(()=>root.querySelector('[role=alertdialog]')?.textContent).toContain('New version: 2.0.0');
    button('Download').click();
    await expect.poll(()=>invoke.mock.calls.at(-1)).toEqual(['mandatory_update_action',{action:'download',version:'2.0.0'}]);
    window.dispatchEvent(new CustomEvent('desktop:mandatory-update-status', {
      detail:{...initial,update:{...initial.update,phase:'downloading',percent:36}},
    }));
    await expect.poll(()=>root.querySelector('progress')?.value).toBe(36);
    await expect.poll(()=>button('Visit download page')?.disabled).toBe(false);
    button('Visit download page').click();
    await expect.poll(()=>root.querySelector('textarea')?.value).toBe('https://example.invalid/update');
    expect(invoke.mock.calls.at(-1)).toEqual(['mandatory_update_action',{action:'page',version:undefined}]);
    window.dispatchEvent(new CustomEvent('desktop:mandatory-update-status', {
      detail:{...initial,update:{...initial.update,phase:'ready',canInstall:true}},
    }));
    await expect.poll(()=>button('Install and restart')?.disabled).toBe(false);
    button('Install and restart').click();
    await expect.poll(()=>invoke.mock.calls.at(-1)).toEqual(['mandatory_update_action',{action:'install',version:'2.0.0'}]);
  } finally {
    await view.destroy();
    root.remove();
    document.title=previousTitle;
    document.documentElement.lang=previousLanguage;
  }
});
