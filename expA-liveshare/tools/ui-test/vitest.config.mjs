import {pinnedRenderParts} from './pinned-render-parts.mjs';
import {pinnedDockArtwork} from './pinned-dock-artwork.mjs';
import {spreadsheetResources} from '../../app/spreadsheet-resources.mjs';
import { existsSync, readFileSync } from 'node:fs';
import { resolve, dirname, sep } from 'node:path';
import {controlIndex,controlPublicExports} from '../control-components.mjs';
import { root } from '../convert.mjs';
import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const adapters = JSON.parse(readFileSync(resolve(root, 'tools/adapter-map.json'), 'utf8'));
const upstreamSuites = adapters.filter(entry => entry.track === 'test' && entry.testImports);
const suiteImports = new Map(upstreamSuites.map(entry => [
  resolve(root, 'upstream/adapters', entry.path), entry.testImports
]));

const controlPackage='@deepseek-ai/dsh-client-ui-primitives/client';
const settingsControls='\0pinned-settings-control-exports';
const settingsOriginals=resolve(root,'upstream/adapters/packages/client/ui-settings-general/src/client')+sep;
const themeOriginals=resolve(root,'upstream/adapters/packages/client/ui-theme/src')+sep;
const documentBase='packages/client/ui-sidebar-documentpreview/src/client/';
const previewControls='\0pinned-image-preview-controls';
const previewPrimitiveOwners=['image/ImageBody.tsx','pdf/pdf.tsx','office/FontNotice.tsx','office/OfficeBody.tsx','zoom/ZoomViewport.tsx','LoadingIndicator.tsx'].map(name=>resolve(root,'upstream/adapters',documentBase+name));
const attachmentControls='\0pinned-attachment-controls';
const attachmentOwners=['MessageImage.tsx','AttachmentRail.tsx'].map(name=>resolve(root,'upstream/adapters/packages/client/ui-attachment/src',name));
const themeControls='\0pinned-theme-controls';
const originalControls='\0pinned-control-exports';
const originalPath=path=>resolve(root,'upstream/adapters',path);
const controlOwners=controlPublicExports(readFileSync(originalPath(controlIndex),'utf8')).owners;

export default defineConfig({
  plugins: [svelte(), ...spreadsheetResources(), {
    name: 'pinned-presentation-styles',
    enforce: 'pre',
    load(id) {
      if(id==='\0pinned-render-parts')return pinnedRenderParts(root,JSON.parse(readFileSync(resolve(root,'upstream/translated.json'))));
      if(id==='\0pinned-dock-artwork')return pinnedDockArtwork(readFileSync(originalPath('packages/client/ui-dockkit/src/client/components/TabPanel.tsx')));
      if(id==='\0pinned-transcript-actions-controls'){
        const p='packages/client/ui-primitives/src/client/';
        return [['IconBranchOutlineRegular, IconCheckOutlineRegular, IconCopyOutlineRegular','icons/index.tsx'],
          ['Tooltip','Tooltip.tsx'],['useClipboardCopy','use-clipboard-copy.ts']].map(([names,file])=>
          'export { '+names+' } from '+JSON.stringify(originalPath(p+file).split(sep).join('/'))+';').join('\n');
      }
      if(id===previewControls){
        const base='packages/client/ui-primitives/src/client/';
        return ['ZoomControls','DraggableImage','StateDot','Button','Tooltip'].map(name=>'export { '+name+' } from '+JSON.stringify(originalPath(base+name+'.tsx').split(sep).join('/'))+';')
          .concat('export { FileTypeIcon, classifyFileType } from '+JSON.stringify(originalPath(base+'FileTypeIcon.tsx').split(sep).join('/'))+';',
            'export { IconWarningTriangleOutlineRegular, IconCloseOutlineRegular } from '+JSON.stringify(originalPath(base+'icons/index.tsx').split(sep).join('/'))+';',
            'export { useDismissOnOutsidePointer } from '+JSON.stringify(originalPath(base+'useDismissOnOutsidePointer.ts').split(sep).join('/'))+';')
          .concat('export { DOCUMENT_ZOOM } from '+JSON.stringify(resolve(root,'app/src/ported/'+base+'document-zoom.ts').split(sep).join('/'))+';').join('\n');
      }
      if(id===attachmentControls) {
        const base='packages/client/ui-primitives/src/client/';
        const groups=[['DraggableImage','DraggableImage'],['ImageLightbox','ImageLightbox'],['icons/index','IconLoadingOutlineRegular,IconRefreshOutlineRegular,IconChevronLeftOutlineRegular,IconChevronRightOutlineRegular']];
        return groups.map(([file,names])=>'export { '+names+' } from '+JSON.stringify(originalPath(base+file+'.tsx').split(sep).join('/'))+';').join('\n');
      }
      if(id===themeControls) {
        const base='packages/client/ui-primitives/src/client/';
        return ['export { Input } from '+JSON.stringify(originalPath(base+'Input.tsx').split(sep).join('/'))+';',
          'export { IconDarkOutlineMedium,IconFollowsystemOutlineMedium,IconLightOutlineMedium,IconChevronDownOutlineRegular,IconChevronUpOutlineRegular } from '
          +JSON.stringify(originalPath(base+'icons/index.tsx').split(sep).join('/'))+';'].join('\n');
      }
      if(id===settingsControls) {
        const base='packages/client/ui-primitives/src/client/';
        const groups=[['Tooltip','Tooltip'],['Switch','Switch'],['Button','Button'],['Modal','Modal'],['Menu','Menu'],['Toast','Toast'],['ConnectionIndicator','ConnectionIndicator'],
          ['icons/index','IconDownloadOutlineRegular, IconLoadingOutlineRegular, IconSettingsOutlineMedium, IconWarningOutlineRegular, IconChevronDownOutlineRegular, IconAgentPresetOutlineMedium, IconArchiveOutlineMedium, IconCloseOutlineRegular, IconDataOutlineMedium, IconPersonalizationOutlineMedium, IconRemoteConnectionOutlineMedium, IconUserOutlineMedium']];
        return ['export {useModalLayer} from '+JSON.stringify(originalPath(base+'useModalLayer.ts').split(sep).join('/'))+';',
          ...groups.map(([file,names])=>'export { '+names+' } from '+JSON.stringify(originalPath(base+file+'.tsx').split(sep).join('/'))+';')].join('\n');
      }
      if(id!==originalControls) return null;
      return [...controlOwners].map(([name,owner])=>
        'export { '+name+' } from '+JSON.stringify(originalPath(owner).split(sep).join('/'))+';'
      ).join('\n');
    },
    resolveId(source, importer) {
      if(source==='virtual:pinned-render-parts')return '\0pinned-render-parts';
      if(source==='virtual:pinned-dock-artwork')return '\0pinned-dock-artwork';
      if (!importer) return null;
      const path = resolve(importer.split('?')[0]);
      const chatActions='packages/client/ui-chat/src/client/chat/';
      if(source===controlPackage&&path===originalPath(chatActions+'MessageIconActions.tsx'))return '\0pinned-transcript-actions-controls';
      if(source==='./message-chrome.ts'&&[chatActions+'MessageIconActions.tsx',chatActions+'use-calendar-day.ts'].some(file=>path===originalPath(file)))
        return resolve(root,'upstream/client',chatActions,'message-chrome.ts');
      if(path===originalPath('packages/client/ui-chat/src/client/chat/TurnTriggerNodeView.tsx')){
        if(source===controlPackage)return originalPath('packages/client/ui-primitives/src/client/icons/index.tsx');
        if(source==='./turn-trigger.ts'||source==='./message-chrome.ts')
          return resolve(root,'upstream/client/packages/client/ui-chat/src/client/chat',source);
      }
      if(source===controlPackage && path===originalPath('packages/client/ui-chat/src/client/chat/ContextBody.tsx'))
        return originalPath('packages/client/ui-primitives/src/client/markdown/JsonBlock.tsx');
      if (source===controlPackage && path===originalPath('packages/client/ui-trajectory/src/client/TrajectoryToolbar.tsx')) return originalPath('packages/client/ui-primitives/src/client/icons/index.tsx');
      if (source==='./trajectory-record.ts' && path===originalPath('packages/client/ui-trajectory/src/client/TrajectoryCell.tsx'))
        return resolve(root,'upstream/client/packages/client/ui-trajectory/src/client/trajectory-record.ts');
      if(source===controlPackage && previewPrimitiveOwners.includes(path))return previewControls;
      if(source==='@deepseek-ai/dsh-util-workspace-path' && ['rpc.ts','image/ImageBody.tsx','office/OfficeBody.tsx'].some(file=>path===originalPath(documentBase+file)))
        return resolve(root,'app/src/ported/packages/util/workspace-path/src/index.ts');
      if(source==='@deepseek-ai/dsh-client-store' && path===originalPath(documentBase+'zoom/store.ts'))
        return resolve(root,'app/src/ported/packages/client/store/src/index.ts');
      if(source===controlPackage && attachmentOwners.includes(path)) return attachmentControls;
      if(source===controlPackage && path.startsWith(themeOriginals)) return themeControls;
      if(source==='@deepseek-ai/schemastery' && path===originalPath('packages/client/ui-theme/src/theme-settings.ts'))
        return resolve(root,'app/src/ported/vendor/schemastery/src/index.js');
      if(source===controlPackage && path.startsWith(settingsOriginals)) return settingsControls;
      if(source===controlPackage && path===originalPath('packages/client/ui-settings-models/src/client/ModelInputTypes.tsx'))
        return originalControls;
      if (path === originalPath('packages/test-support/remote-mock/src/streams.ts') && source === '@deepseek-ai/dsh-typert-protocol')
        return resolve(root,'app/src/gateway/protocol/index.js');
      if(path===originalPath('packages/api/remotes/src/client/index.ts')) {
        const owner=/^@deepseek-ai\/([\w-]+)\/remote$/.exec(source);
        if(owner) return resolve(root,'upstream/remote-contributions',owner[1]+'.js');
      }
      if(path.startsWith(resolve(root,'upstream/remote-contributions')+sep) && source==='@deepseek-ai/dsh-typert-protocol/remote-info')
        return originalPath('packages/typert/protocol/src/remote-info.ts');
      const imports = suiteImports.get(path);
      if (imports && Object.hasOwn(imports, source)) return resolve(root, imports[source]);
      if (!source.startsWith('.')) return null;
      for (const folder of ['presentation', 'tsx-projections', 'adapters', 'client']) {
        const originals = resolve(root, 'upstream', folder) + sep;
        if (!path.startsWith(originals)) continue;
        const target = resolve(dirname(path), source);
        if (!target.startsWith(originals)) return null;
        // Prefer pinned original code. Identical preserved CSS and TS modules
        // live in the product tree and need no second checked-in copy.
        if (existsSync(target)) return null;
        if (folder === 'tsx-projections') {
          const pinned = resolve(root, 'upstream/adapters', target.slice(originals.length));
          if (existsSync(pinned)) return pinned;
        }
        const retained = resolve(root, 'app/src/ported', target.slice(originals.length));
        if (existsSync(retained)) return retained;
      }
      return null;
    }
  }],
  resolve: { conditions: ['browser'] },
  test: { environment: 'jsdom', include: ['tools/ui-test/*.test.js', 'app/src/transcript-feedback/trajectory-folds.test.js', 'app/src/transcript-feedback/trajectory-viewport.test.js', 'app/src/transcript-feedback/trajectory-timeline.test.js', 'app/src/transcript-feedback/trajectory-result.test.js', 'app/src/trajectory-toolbar/toolbar.test.js', 'app/src/trajectory-cell/cell.test.js', ...upstreamSuites.map(entry => 'upstream/adapters/' + entry.path)] }
});
