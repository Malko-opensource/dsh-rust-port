import {welcomeFlowFiles,welcomeFlowSources} from './desktop-welcome-flow.mjs';
import {desktopWelcomeUiFiles,desktopWelcomeUiSources} from './desktop-welcome-ui.mjs';
import {desktopWelcomeRuntimeSources,desktopWelcomeRuntimeTarget,desktopWelcomeRuntimeContract} from './desktop-welcome-runtime.mjs';
import {welcomeWindowSources,welcomeWindowTarget,welcomeWindowContract,welcomePreloadTarget,welcomePreload} from './desktop-welcome-window.mjs';
import {desktopFeedContract,feedCoordinator,feedProvider,feedTarget} from './desktop-feed.mjs';
import {verifyUpdaterInput,updaterInput,updaterTarget} from './desktop-release-eligibility.mjs';
import {verifyDownloadInputs,providerInput,nsisInput,downloadTarget} from './desktop-update-download.mjs';
import {desktopUpdateJournal,journalSource,journalMain,journalTarget} from './desktop-update-journal.mjs';
import {desktopUpdateSchedule,durationSource,scheduleSource,scheduleTarget} from './desktop-update-schedule.mjs';
import {desktopMandatoryPolicy,policySource,policyTarget} from './desktop-mandatory-policy.mjs';
import {historicalInputSource,historicalInputTarget,historicalInputContract} from './historical-generation-input.mjs';
import {configurationMain,configurationCopy,configurationTarget,desktopConfigurationPrompt} from './desktop-configuration-prompt.mjs';
import {desktopDevtoolsSource,desktopDevtoolsTarget,desktopDevtoolsContract} from './desktop-devtools.mjs';
import {desktopMainFailureSource,desktopMainFailureTarget,desktopMainFailureContract} from './desktop-main-failure.mjs';
import {desktopProtocolSource,desktopProtocolContract,desktopProtocolTarget} from './desktop-protocol.mjs';
import {desktopWebEntry,desktopWebEntrySource,desktopBrandFontLicense,desktopWebViteSource,desktopInjectionClientFiles,desktopInjectionSources} from './desktop-web-entry.mjs';
import {indexInjectionSources,indexInjectionTarget,indexInjectionContract,indexInjectionThemeTarget,indexInjectionTheme} from './index-injections.mjs';
import {hostStreamSources,hostStreamTarget,hostStreamContract} from './host-stream.mjs';
import {liveToolContract,liveToolSource,liveToolTarget} from './live-tool-results.mjs';
import {backendControllerContract,backendControllerSources,backendControllerTarget} from './backend-controller.mjs';
import {backendDiagnosticContract,backendDiagnosticSources,backendDiagnosticTarget} from './backend-diagnostic.mjs';
import {clientStartupFiles,clientStartupSources} from './client-startup.mjs';
import {reportJobContract,reportJobSources,reportJobTarget} from './operation-report-job.mjs';
import {operationHistoryContract,operationHistorySources,operationHistoryTarget} from './operation-history.mjs';
import {operationJournalContract,operationJournalSources,operationJournalTarget} from './operation-journal.mjs';
import {trajectoryTimelineControls,trajectoryTimelineSource,trajectoryTimelineTarget} from '../app/src/transcript-feedback/trajectory-timeline-source.mjs';
import {trajectoryResultViewFiles,trajectoryResultOwnerFiles,resultViewSource,resultOwnerSource}
  from '../app/src/transcript-feedback/trajectory-result-source.mjs';
import {trajectoryToolbarFiles,trajectoryToolbarSource} from '../app/src/trajectory-toolbar/source.mjs';
import {timingSource,trajectoryTimingFiles} from '../app/src/trajectory-cell/timing-source.mjs';
import {statisticsFiles,statisticsSources,statisticsTargets} from './statistics.mjs';
import {rowMarqueeFiles,rowMarqueeSources,rowMarqueeTargets} from './row-marquee.mjs';
import {trajectoryCellFiles,trajectoryCellSource,trajectoryRecordTypes,trajectoryRecordSource,
  trajectoryTokenRowsFiles,trajectoryTableSource,trajectoryRequestNumbersFiles,trajectoryUsageViewSource} from '../app/src/trajectory-cell/source.mjs';
import {rendererDiagnosticFiles} from './renderer-diagnostics.mjs';
import {officePreviewContract,officePreviewTarget} from './office-preview.mjs';
import {officeProfileSchema,officeProfileTarget} from './office-profile.mjs';
import {contextMenuViews} from './context-menu-views.mjs';
import {checkRipgrepPackages} from './ripgrep-resources.mjs';
import {workspaceListContract,workspaceListSources,workspaceListTarget} from './workspace-list.mjs';
import {workspaceSearchContract,workspaceSearchSources,workspaceSearchTarget} from './workspace-search.mjs';
import {workspaceBrowserViews} from './workspace-browser-views.mjs';
import {workspaceFilesContract,workspaceFilesTarget} from './workspace-files.mjs';
import {localWatchContract,localWatchSources,localWatchTarget} from './local-watch.mjs';
import {workspaceChangesContract,workspaceChangesSources,workspaceChangesTarget} from './workspace-changes.mjs';
import {officeKitEngineContract,officeKitEngineSources,officeKitEngineTarget} from './office-kit-engine.mjs';
import {connectionConfig,connectionHostSource} from './connection-config.mjs';
import {nativeGatewayTarget, withNativeDocumentStream} from './native-document-stream.mjs';
import {spreadsheetViews} from './spreadsheet-views.mjs';
import {stylesheetDeclarations,styleConfigInput,stylesheetTypesByAsset,stylesheetCandidates} from './stylesheet-declarations.mjs';
import {browserStyleOwners} from './browser-style-owners.mjs';
import {nativeDataFragmentProbe} from './native-data-closures-parity.mjs';
import {nativeImportSourcePaths} from './reference-native-imports.mjs';
import {nativeFactoryModules,nativeFactorySourcePaths} from './native-factory-modules.mjs';
import {nativeImportModules} from './native-import-modules.mjs';
import {compilerMemberBodies} from './compiler-member-bodies.mjs';
import {hostFunctionBodies} from './host-function-bodies.mjs';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe} from './node-core-parity.mjs';
import {nativeByteGuards} from './native-byte-guards.mjs';
import {byteGuardProbe} from './native-byte-guard-parity.mjs';
import {nativeLatestObservers} from './native-latest-observers.mjs';
import {latestObserverProbe,latestObserverRegistry} from './native-latest-observers-parity.mjs';
import {errnoRegistry,nativeErrnoPredicates} from './native-errno-predicates.mjs';
import {errnoPredicateProbe} from './native-errno-parity.mjs';
import {configuredHostPlugins,configuredHostTarget} from './configured-host-plugins.mjs';
import {linkedSettingConfigs} from './linked-setting-configs.mjs';
import {multiInputProjections} from './multi-input-projections.mjs';
import {firstPassViews} from './first-pass-views.mjs';
import {displayProfilePath,displayTextPath,displayTextTarget,packageDisplayText} from './package-display-text.mjs';
import {nativeTextTableRustProbe} from './native-text-table-parity.mjs';
import {nativeTextTables} from './native-text-tables.mjs';
import {nativeStringLookups, lookupInput, iconTableContract, lookupProbe} from './native-string-lookups.mjs';
import {startupEntrySources,startupEntryContract,startupEntryTarget} from './startup-entry-audit.mjs';
import {recomposeSource,recomposeTarget,profileRecompositionContract} from './profile-recomposition.mjs';
import {profileConditionContract, profileConditionSources, profileConditionTarget} from './profile-conditions.mjs';
import {systemMessageContract, systemMessageSource, systemMessageTarget} from './v4-system-message.mjs';
import {messageOwnerContract,messageOwnerSource,messageOwnerTarget} from './v4-message-owners.mjs';
import {retiredSyntaxContract,retiredSyntaxSource,retiredSyntaxTarget} from './v4-retired-syntax.mjs';
import {bootPatchInputsContract,bootPatchInputsSource,bootPatchInputsTarget} from './boot-patch-inputs.mjs';
import {platformMetadataContract,platformMetadataSource,platformMetadataTarget} from './platform-client-metadata.mjs';
import {toolResultContract, toolResultSource, toolResultTarget} from './v4-tool-result.mjs';
import {nativePathDrafts} from './native-path-expressions.mjs';
import {productPathExpressions,isPathOwner} from './product-path-expressions.mjs';
import {nativePathCalls,nativePathInput,nativePathTarget} from './native-path-calls.mjs';
import {hostProjectInputs} from './host-project-inputs.mjs';
import {nativeDataClosures} from './native-data-closures.mjs';
import {nativeValueBodies} from './native-composed-modules.mjs';
import {publicRecordConsumers} from './public-record-consumers.mjs';
import {editorPatchManifest} from './browser-editor-packages.mjs';
import {applyPackagePatches} from './prepare-spreadsheet.mjs';
import {spreadsheetResources,spreadsheetPatchManifest} from './spreadsheet-build.mjs';
import {crashReportTarget,crashReportContract} from './crash-report.mjs';
import {desktopRecoveryContract} from './desktop-recovery.mjs';
import {desktopQuitContract} from './desktop-quit.mjs';
import {jobOutputRing,ringSource,ringTarget} from './job-output-ring.mjs';
import {jobOutputPump,pumpSource,pumpTarget} from './job-output-pump.mjs';
import {localJobRecords,jobsSource,jobsTarget} from './local-job-records.mjs';
import {localJobEvents,eventsSource,eventsTarget} from './local-job-events.mjs';
import {sqliteSessionAppend,sqliteAppendSource,sqliteAppendTarget} from './sqlite-session-append.mjs';
import {sqliteLiveBuffer,bufferSource,bufferTarget} from './sqlite-live-buffer.mjs';
import {sqliteRecovery,recoverySource,recoveryTarget} from './sqlite-recovery.mjs';
import {sqliteColdWriter,coldWriterSource,coldWriterTarget} from './sqlite-cold-writer.mjs';
import {sqliteCompaction,vacuumSource,vacuumTarget} from './sqlite-compaction.mjs';
import {admissionSource,admissionTarget,updateAdmissionContract} from './desktop-update-admission.mjs';
import {desktopLocaleContract} from './desktop-locale.mjs';
import {desktopTrayContract} from './desktop-tray.mjs';
import {nativeShortcutPolicy} from './native-shortcut-policy.mjs';
import {dockLayoutAdapters} from './dock-layout.mjs';
import {dockEngineExports,sidebarTabInfo,sidebarPopupDestination} from './sidebar-dock.mjs';
import {shortcutInput,shortcutLocale,workspaceAddShortcut,nativeShortcutTarget} from './shortcut-input.mjs';
import { shortcutContract, shortcutIpc } from './shortcut-contract.mjs';
import {documentViews,documentRegistration,documentPdfBuild,documentBuildSource} from './document-views.mjs';
import {documentHostSource,documentConfig} from './document-config.mjs';
import { browserViews, sidebarBrowserPlugin } from './browser-views.mjs';
import {localeNamespaces,slotOwner,localeOwner,localePackageImports} from './locale-namespaces.mjs';
import {browserPageTypes} from './browser-page-types.mjs';
import {browserErrorCatalog,catalogTarget,frameSource} from './browser-error-catalog.mjs';
import { desktopBrowserBridge, desktopBrowserContract, externalWindowPolicy } from './desktop-browser.mjs';
import ts from 'typescript';
import {remoteErrors, renderRemoteErrors} from './remote-errors.mjs';
import { browserHook } from './browser-hook.mjs';
import { browserDeclarations, browserModule } from './browser-declarations.mjs';
import { embeddedLocaleDictionaries, localeSubset } from './locale-subset.mjs';
import { fileGlyphs } from './file-glyphs.mjs';
import { literalSets, literalSetModule } from './literal-set.mjs';
import { execFileSync } from 'node:child_process';
import { createHash, randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, posix, resolve } from 'node:path';
import { compile, compileModule } from 'svelte/compiler';
import { scalarProbeDispatch } from './reference-scalars.mjs';
import {launchContract} from './launch-environment.mjs';
import { clientDeclaration } from './client-values.mjs';
import { projectionFolds } from './projection-folds.mjs';
import { projectionViews, cacheDomainContract } from './projection-views.mjs';
import { directoryContract } from './default-directory.mjs';
import {publicationContract} from './attachment-publication.mjs';
import {requestContract,compressionContract} from './request-image.mjs';
import {geometryPath,lowerGeometry,rasterPolicy} from './raster-policy.mjs';
import { imageReadContract, imageStorePath } from './image-store.mjs';
import {desktopThemeSchema, desktopThemeDocuments, themeHostPath} from './desktop-theme.mjs';
import { configCatalog, nativeConfigCatalog } from './plugin-config.mjs';
import {sessionErrorSites} from './session-error-sites.mjs';
import {errorCatalog, errorDispatch} from './error-classes.mjs';
import { scalarFunctions } from './scalar-functions.mjs';
import { scalarExports } from './scalar-exports.mjs';
import { declarationValueProbe } from './reference-declaration-values.mjs';
import { convertElectronPreloads } from './electron-preload.mjs';
import { projectionInputCases } from './tsx-projections.mjs';
import { uiScalarLinks } from './ui-scalar-links.mjs';
import { nativeModuleFacades } from './native-module-facades.mjs';
import { recordBodySupport, recordFunctionBodies } from './record-function-bodies.mjs';
import {linkedScalarCalls,linkedScalarSupport} from './linked-scalar-calls.mjs';
import {nativePredicates} from './native-predicates.mjs';
import {isLinkedBuildInput} from './linked-scalar-build.mjs';
import {predicateConsumers} from './predicate-consumers.mjs';
import {publicTypeCompositions,publicTypeSupport} from './public-type-compositions.mjs';
import {projectedBarrelExports} from './tsx-projections-barrels.mjs';
import {projectViewGraph} from './tsx-projections-graph.mjs';
import {primaryViewConsumers,requestedViewMounts,materializeViewMounts} from './product-view-mounts.mjs';
import { electronIpcContracts, electronIpcTarget, holdsShortcutRecordingCarrier } from './electron-ipc-contracts.mjs';
import { electronIpcBodies, electronIpcBodiesTarget } from './electron-ipc-bodies.mjs';
import { electronCleanup, electronCleanupSources, verifyElectronCleanupOwners } from './electron-cleanup.mjs';
import { holdsBrowserPreloadOwners } from './electron-preload-carriers.mjs';
import { parseModule, partialScalarDeclarations, renderRust } from './language.mjs';
import { root } from './convert.mjs';
import {controlTypeModule} from './control-type-modules.mjs';
import {controlComponent,controlIndex,controlIndexTarget,controlPublicExports,controlSources} from './control-components.mjs';
import { presentationComponent } from './presentation-component.mjs';
import { svgComponent } from './svg-component.mjs';
import { styleDependencies, isStyleAsset } from './style-modules.mjs';
import { productIcons, iconPath } from './product-icons.mjs';
import {patchContract} from './fs-patch.mjs';
import {patchAdmissionContract} from './patch-admission.mjs';
import {observationPolicyContract} from './observation-policy.mjs';
import {imageToolContract} from './image-tool.mjs';
import {readToolContract} from './read-tool.mjs';
import {terminalOutputPath,terminalOutputContract} from './terminal-output.mjs';
import {releasedHeaderContract} from './session-header-catalog.mjs';
import {headerReferencePaths} from './reference-session-headers.mjs';
import {sessionJsonPath,sessionJsonContract} from './session-format-json.mjs';
import {sessionOutputPath,sessionOutputContract} from './terminal-session-output.mjs';
import {wireCatalog,wireModuleId} from './wire-catalog.mjs';
import { brandTypes } from './brand-types.mjs';
import { contracts } from './contracts.mjs';
import { dataGraph, dataInitializers } from './data-module.mjs';
import { entryMenu } from './entry-customization.mjs';
import {popupViews} from './popup-views.mjs';
import {componentMenu,popupTypes,popupPublicExports} from './component-menu.mjs';
import {guideMoreMenu,guideBodyPath} from './controlled-slot-menu.mjs';
import { guideSlots } from './guide-slots.mjs';
import {factoryOutlet} from './factory-outlet.mjs';
import {shellViews} from './shell-views.mjs';
import {themeViews} from './theme-views.mjs';
import {assemblyPath,assemblyTarget,ownerTarget,workspaceInput,remoteContributions,remoteImports} from './remote-contributions.mjs';
import {gatewayDeclarations,gatewayResolver,gatewayTypeConfig,generatedTypePath} from './gateway-declarations.mjs';
import {projectTypeInputs,projectTypeRoutes} from './project-type-inputs.mjs';
import {elementReturnDeclarations,viewElementHelper} from './view-return-types.mjs';
import {browserProjects,originalProjectDeclarations} from './original-projects.mjs';
import {presentationTypes,presentationTypeTarget} from './client-presentation-types.mjs';
import {publishedClientSurfaceLinks} from './client-surface-links.mjs';
import {projectHelperPackageResolver} from './project-helper-packages.mjs';
import {projectCheckedRelativeHelpers,projectHelperCandidate,projectHelperGroups} from './project-checked-relative-helpers.mjs';
import {browserRuntimeLinks,requiredBrowserValues,checkPublishedBrowserTargets} from './browser-runtime-links.mjs';
import {browserProjectionOwners} from './browser-projection-owners.mjs';
import {existingProjectionForwards,nativeOnlyBrowserSources,projectionFacadeCandidates,browserProjectionFacades} from './browser-projection-facades.mjs';
import {runtimeResolution} from './browser-projection-owners.mjs';
import {retainedBrowserValues} from './retained-browser-values.mjs';
import {clientBuildPreset} from './discover-package-clients.mjs';
import {compileGatewayProtocol, protocolPath, protocolTarget} from './gateway-protocol.mjs';
import {profileEditorContract} from './profile-editor.mjs';
import {settingsFormContract} from './settings-form.mjs';
import {connectionTypes} from './connection-types.mjs';
import {settingsRoot,settingsRootPath} from './settings-root.mjs';
import { slotBindings } from './slot-bindings.mjs';
import { guideCards } from './guide-cards.mjs';
import { slotDispatch } from './slot-dispatch.mjs';
import { moduleStyles } from './module-styles.mjs';
import { clientValues } from './client-values.mjs';
import {dragResourceContract} from './drag-resource.mjs';
import {fileDragContract, fileAddressContract, addressSource} from './desktop-file-drag.mjs';
import {attachmentViews} from './attachment-views.mjs';
import {readBlockDeclarations} from './tsx-external-store.mjs';
import {transcriptActionFiles,actionSources,actionTargets} from './transcript-actions.mjs';
import {transcriptTriggerFiles,triggerSources,triggerTargets} from './transcript-triggers.mjs';
import {transcriptFeedbackFiles} from './transcript-feedback.mjs';
import {transcriptPromptFiles} from './transcript-prompt.mjs';
import {markdownCorpus,corpusPath,markdownPins,markdownSources,markdownTarget,markdownView} from './markdown-views.mjs';
import {browserLibraries} from './browser-libraries.mjs';
import { clientModules, clientResolver, linkClientSource, requireCurrentBrowserLinks } from './client-modules.mjs';
import { atomicPolicy } from './atomic-policy.mjs';
import { dumpContracts } from './dump-contracts.mjs';
import { profileContracts } from './profile-contracts.mjs';
import {sessionDerivations, derivationsPath} from './session-derivations.mjs';
import {isBuildConfig,hostRoleInput,hostRoles,plainHostFace,erasedHostFace,nativeHostFaces} from './host-faces.mjs';
import {packagedModules} from './packaged-modules.mjs';
import {moduleQueue,moduleRegistryPath,graphContract} from './module-queue.mjs';
import {userDataSwitch} from './desktop-user-data.mjs';
import {accountNoticeSource,settingsPlugin,settingsPluginPath,settingsPluginTarget} from './settings-plugin.mjs';
import {quotaHostSource,quotaHostTarget,quotaNoticeEvent,quotaNoticeHost,quotaNoticeSource,quotaNoticeTarget} from './quota-notice.mjs';
import {settingsViews,settingsViewModule} from './settings-views.mjs';
import {desktopUpdatePresentation} from './desktop-update-presentation.mjs';
import {desktopSettingsContract} from './desktop-settings.mjs';
import {configurationFailureContract} from './desktop-settings-failure.mjs';
import {desktopProfileOwnership} from './desktop-profile-ownership.mjs';
import {desktopWindowContract,primaryPath} from './desktop-window.mjs';
import {contextMenuContractTarget,desktopContextMenu} from './desktop-context-menu.mjs';
import {bootStateTypes} from './boot-page.mjs';
import {rendererLifecycle} from './renderer-lifecycle.mjs';
import {nativeErrorFacades} from './native-error-facades.mjs';
import {rendererSlotSources} from './root-slots.mjs';
import {projectLocaleScopes} from './client-locale-scopes.mjs';
import {slotPublicTypes,slotRendererPath} from './slot-public-types.mjs';
import {sessionLease} from './session-lease.mjs';
import {sessionArtifacts} from './session-artifacts.mjs';
import { storageSql } from './storage-sqlite.mjs';
import { sessionSql, sqlPrefix } from './session-sql.mjs';
import { resourceInput, packageResources } from './package-resources.mjs';
import {nativeDesktopRelease, desktopRuntimeInputs, desktopRuntimeTarget} from './native-desktop-release.mjs';
import {installedCliEntry,installedCliSource,installedCliTarget} from './installed-cli-entry.mjs';
import {commandCopy,commandCopySource,commandCopyTarget} from './desktop-command-copy.mjs';
import {startupBoundary,startupBoundarySource,startupBoundaryTarget} from './startup-boundary.mjs';
import {languageRow,languageRowSource,languageRowTarget} from './language-row.mjs';
import { inspectSource } from './inspect-source.mjs';

const json = value => JSON.stringify(value, null, 2) + '\n';
const timingsSeconds = {};
let phaseStarted = performance.now();
function finishPhase(name) {
  const now = performance.now();
  timingsSeconds[name] = Number(((now - phaseStarted) / 1000).toFixed(2));
  if (process.env.DSH_PORT_PROGRESS === '1') console.error(`${name} ${timingsSeconds[name]}s`);
  phaseStarted = now;
}
const readJson = path => JSON.parse(readFileSync(resolve(root, path), 'utf8'));
const baseline = readJson('upstream/baseline.json');
const rules = readJson('tools/port-rules.json');
const readMountedArtifact=path=>readFileSync(resolve(root,path),'utf8');
const shortcutRecordingOwner=readMountedArtifact('desktop/src/shortcut_host.rs');
const shortcutRecordingAlias=shortcutRecordingOwner.includes('crate::electron_ipc_contracts::shortcuts_recording::');
if (shortcutRecordingAlias && !holdsShortcutRecordingCarrier(readMountedArtifact)) {
  throw Error('The mounted shortcut recording IPC carrier or registration changed');
}
const adapters = new Map();
for (const row of readJson('tools/adapter-map.json')) {
  if (adapters.has(row.path)) throw Error('Duplicate adapter mapping: ' + row.path);
  adapters.set(row.path,row);
}
const originals = new Map(baseline.files.map(row => [row.path, row]));
const diagnostic = (error, path) => error.message.startsWith(path + ':') ? error.message.slice(path.length + 1) : error.message;
const firstPassOnly=process.argv[2]==='--first-pass';
const repo=process.argv[firstPassOnly?3:2];
if(!repo||process.argv.length!==(firstPassOnly?4:3))throw Error('usage: node tools/port-tree.mjs [--first-pass] upstream-checkout');

const git = (args, extra = {}) => execFileSync('git', ['-C', repo, ...args], { maxBuffer: 128 * 1024 * 1024, ...extra });
const facade = ts.parseConfigFileTextToJson('tsconfig.base.json',git(['show',baseline.revision + ':tsconfig.base.json']).toString());
if (facade.error || !facade.config.compilerOptions.paths) throw Error('Missing pinned source-resolution facade');
const clientPaths = facade.config.compilerOptions.paths;
const browserPackages = readJson('package-lock.json').packages;
const upstreamLock = git(['show', baseline.revision + ':pnpm-lock.yaml']).toString();
checkRipgrepPackages(git(['show', baseline.revision + ':packages/util/ripgrep/package.json']), upstreamLock, browserPackages);
const regexParser = browserPackages['node_modules/@eslint-community/regexpp'];
if (!regexParser?.integrity || !upstreamLock.includes("\n  '@eslint-community/regexpp@"+regexParser.version+"':\n    resolution: {integrity: "+regexParser.integrity+"}"))
  throw Error('ECMAScript regular expression parser must match the pinned upstream lock');
const cssCompiler = browserPackages['node_modules/lightningcss'];
if (!cssCompiler?.integrity || !upstreamLock.includes('\n  lightningcss@' + cssCompiler.version + ':\n    resolution: {integrity: ' + cssCompiler.integrity + '}')) {
  throw Error('Module stylesheet compiler must match the pinned upstream lock');
}
function* pinnedBlobs(selected) {
  for (let start=0;start<selected.length;start+=80) {
    const chunk = selected.slice(start,start+80);
    const data = git(['cat-file','--batch'],{input:chunk.map(row=>row.blob+'\n').join('')});
    let offset=0;
    for (const row of chunk) {
      const newline=data.indexOf(10,offset);
      const [blob,kind,size]=data.subarray(offset,newline).toString().split(' ');
      if (blob!==row.blob || kind!=='blob') throw Error('Unexpected Git response: '+row.path);
      const bytes=data.subarray(newline+1,newline+1+Number(size));
      yield [row,bytes];
      offset=newline+2+bytes.length;
    }
  }
}
const tracked = git(['ls-tree', '-r', '-z', baseline.revision]).toString().split('\0').filter(Boolean).map(record => {
  const tab = record.indexOf('\t');
  const [mode, , blob] = record.slice(0, tab).split(' ');
  const path = record.slice(tab + 1);
  return {path,blob,mode};
});
const seen = new Set(tracked.map(r=>r.path));
const readSources = selected => new Map([...pinnedBlobs(selected)].map(([row,raw])=>[row.path,raw]));
const builds = readSources(tracked.filter(row=>isBuildConfig(row.path)));
const declaredHosts = hostRoles(builds,seen);
const hostRoots = new Set([...declaredHosts.values()].map(role=>dirname(role.config)));
const roleInputs = readSources(tracked.filter(row=>hostRoleInput(row.path,hostRoots)));
const hostPaths = hostRoles(roleInputs,seen,declaredHosts);
const records = tracked.map(({path,blob,mode}) => {
  const adapter = adapters.get(path);
  let track;
  if (adapter) track = adapter.track;
  else if (/^(vendor|patches)\//.test(path)) track = 'dependency';
  else if (/(^|\/)(__tests__|tests?|e2e|fixtures|benchmarks|snapshots)(\/|$)|\.(test|spec|bench)\./.test(path)) track = 'test';
  else if (/^(docs|website|\.github|scripts|\.agents|\.claude)\//.test(path)) track = 'support';
  else if (/^apps\/(desktop|desktop-host)\/(src\/client|renderer)\//.test(path)) track = 'ui';
  else if (/^apps\/(desktop|desktop-host|desktop-publisher)\//.test(path)) track = 'shell';
  else if (hostPaths.has(path)) track = 'runtime';
  else if (/^apps\/web\/|^packages\/client\/|\/src\/client\/|\.tsx$/.test(path)) track = 'ui';
  else if (/^(apps|packages|native|python)\//.test(path)) track = 'runtime';
  else track = 'support';
  const executableSource = /^(apps|packages)\/.+\/src\//.test(path);
  const valueTs = path.endsWith('.ts') && !path.endsWith('.d.ts');
  let status = 'review';
  if (adapter) status = 'adapted-scope';
  else if (mode === '100644' || mode === '100755') {
    if (executableSource && ['runtime', 'shell'].includes(track) && valueTs) status = 'try-rust';
    else if (executableSource && track === 'ui' && path.endsWith('.tsx')) status = 'try-svelte';
    else if (['ui', 'shell', 'runtime'].includes(track) && /\.(?:ts|tsx|js|jsx|mjs|cjs|cpp|c|rs|py)$/.test(path)) status = 'queued';
  }
  const byTrack = {
    runtime: ['rust-values', 'module-initialization'],
    shell: ['tauri-window-ipc', 'async-lifetime'],
    ui: ['svelte-markup', 'svelte-lifecycle']
  };
  const ruleIds = status === 'review' ? ['source-role'] : [...(byTrack[track] ?? ['source-role'])];
  if (track === 'shell' && status === 'try-rust') ruleIds.push('rust-values', 'module-initialization');
  if (hostPaths.has(path)) ruleIds.push('host-build-face');
  return { path, blob, track, status, ruleIds, ...(hostPaths.has(path) && {hostRole:hostPaths.get(path)}) };
});
for (const path of [...adapters.keys(), ...originals.keys()]) if (!seen.has(path)) throw new Error('missing pinned source: ' + path);

// These nominal wire types are transparent strings only in the pinned
// brand and alias declarations. Fail closed when any of them changes.
const brandEvidence = {
  'packages/util/brand/src/index.ts':'7f89f3eddc5e78208da31eb0a6a40b09aa3f71fd',
  'packages/workspace/workspace/src/types.ts':'aa47a386277b8b44c3bdf815223c6a7d54b49103',
  'packages/core/session/src/types.ts':'f6c42f6de232140cf07c4432463d7ec4285a3a5c'
};
for (const [path,blob] of Object.entries(brandEvidence)) {
  if (records.find(row => row.path === path)?.blob !== blob) throw Error('review nominal wire type: ' + path);
}
const output = new Map();
const rust = [], svelte = [], adapted = [], client = [], dataModules = [], nativeContracts = [], iconModules = [], styles = [], recordsOnWire = [], branded = [];
const completeContracts = new Set();
const nativeDomains = new Map();
const stringSets = [];
const presentationSources = new Map(), presentations = [];
const clientSources = new Map(), nativeSources = new Map();
const styleFiles = new Map();
const gatewayVendorTypes = new Map();
const typeSources = new Map(), typePackages = new Map();
const browserResource = row => row.track === 'ui' && row.path.includes('/src/') &&
  (row.path.endsWith('.css') || isStyleAsset(row.path) || row.path.endsWith('/Montserrat-OFL.txt'));
const resourceInputs = new Map();
const hostFaces = [];
const sourceRows = records.filter(row => hostPaths.has(row.path) || resourceInput(row) || /\.(?:[cm]?ts|tsx)$/.test(row.path) || row.status === 'adapted-scope' || browserResource(row));
for (const [row,raw] of pinnedBlobs(sourceRows)) {
    const hash = row.blob;
    if (resourceInput(row)) resourceInputs.set(row.path, {row, raw});
    if (row.path.endsWith('/package.json')) {
      const pkg = JSON.parse(raw.toString('utf8'));
      if (pkg.name && pkg.exports) typePackages.set(pkg.name, {root: dirname(row.path), exports: pkg.exports});
    }
    if (['runtime','ui','shell'].includes(row.track) && /\.tsx?$/.test(row.path)) typeSources.set(row.path, raw);
    if (/^vendor\/[^/]+\/src\/.+\.tsx?$/.test(row.path)) gatewayVendorTypes.set(row.path, raw);
    if (browserResource(row)) styleFiles.set(row.path, raw);
    if (/\.(?:[cm]?ts|tsx)$/.test(row.path)) {
      row.analysis = inspectSource(row.path, raw.toString('utf8'));
      const add = rule => { if (!row.ruleIds.includes(rule)) row.ruleIds.push(rule); };
      const { flags, imports } = row.analysis;
      if (flags.includes('async') || imports.dynamic) add('async-lifetime');
      if (flags.includes('number-or-missing') && ['runtime', 'shell'].includes(row.track)) add('numbers-and-missing-values');
      if (flags.includes('electron')) add('tauri-window-ipc');
      const guestApi = flags.includes('electron-webview-guest');
      if (guestApi || row.path.includes('/ui-sidebar-browser/src/client/electron/') ||
          row.path === 'apps/desktop/src/preload-browser.ts') add('webview2-guest');
      if (flags.includes('react') || flags.includes('jsx')) add('svelte-lifecycle');
      if (imports.typeOnly || imports.staticValue || imports.dynamic) add('module-initialization');
    }
    if (row.path === 'packages/client/ui-conversation/src/client/locales.ts') {
      const tree = ts.createSourceFile(row.path, raw.toString('utf8'), ts.ScriptTarget.Latest, true);
      output.set('app/src/ported/packages/client/ui-conversation/src/client/history-image-labels.js', localeSubset(tree, [
        'image.label', 'image.openOriginal', 'image.openOriginalLabel', 'image.loading', 'image.loadFailed', 'image.preview', 'image.closePreview'
      ]));
      row.ruleIds.push('locale-subset');
    }
    let contract;
    const pathHash = createHash('sha256').update(row.path).digest('hex').slice(0, 12);
    const id = 'port_' + basename(row.path).split('.')[0].toLowerCase().replace(/[^a-z0-9_]/g, '_') + '_' + pathHash;
    if (['runtime', 'shell'].includes(row.track) && row.analysis && row.path.endsWith('.ts') && row.path.includes('/src/')) {
      const brands = brandTypes(row.path, raw.toString('utf8'));
      if (brands) {
        const target = 'runtime/src/brands/' + id + '.rs';
        const source = 'upstream/contracts/' + id + '.ts';
        output.set(source, raw);
        const aliases = brands.types.map(b => 'pub type T_' + b.name + ' = crate::brand::Branded' + b.primitive + '<super::B_' + b.label + '>;');
        const constructors = brands.functions.map(f => 'pub fn f_' + f.name + '(value: ' + (f.primitive==='String' ? 'crate::wire::WireText' : 'f64')
          + ') -> T_' + f.returns + ' { T_' + f.returns + '::new(value) }');
        output.set(target, ['#![allow(non_camel_case_types, non_snake_case)]', ...aliases, ...constructors, ''].join('\n'));
        branded.push({path:row.path,gitBlob:hash,source,target,module:id,types:brands.types,functions:brands.functions});
        row.brandsTarget = target;
        row.ruleIds.push('nominal-type');
        if (brands.whole && row.status === 'try-rust') { row.status = 'rust-brands-emitted'; row.targets=[target]; }
      }
      contract = contracts(row.path, raw.toString('utf8'));
      if (contract) {
        const target = 'runtime/src/contracts/' + id + '.rs';
        const source = 'upstream/contracts/' + id + '.ts';
        output.set(target, contract.code); output.set(source, raw);
        nativeDomains.set(row.path,new Map(contract.items.map(item=>[item.name,{
          values:item.values,rust:'crate::contracts::'+id+'::T_'+item.name,
        }])));
        nativeContracts.push({ path: row.path, gitBlob: hash, module: id, source, target, types: contract.items.map(x => x.name) });
        row.contractTarget = target;
        if (!contract.otherTypes) completeContracts.add(row.path);
        row.ruleIds.push('literal-contract');
      }
    }
    if (row.path === iconPath) {
      const { output: icons, icons: components, index } = productIcons(raw.toString('utf8'), hash);
      const source = 'upstream/adapters/' + row.path;
      output.set(source, raw);
      for (const [path, code] of icons) {
        if (path.endsWith('.svelte')) compile(code, {filename: path, generate: 'client'});
        output.set(path, code);
      }
      iconModules.push({ path: row.path, gitBlob: hash, source, index, components });
      row.targets = [...icons.keys()];
      row.status = 'svelte-emitted';
      continue;
    }
    if (row.track === 'runtime' && !adapters.has(row.path) && /\/src\/index\.[tj]s$/.test(row.path)) {
      const manifest = resourceInputs.get(row.path.replace(/\/src\/index\.[tj]s$/,'/package.json'));
      const pkg = manifest && JSON.parse(manifest.raw);
      const root = pkg?.exports?.['.'];
      if ((root?.default ?? root) === './lib/index.js') {
        const face = plainHostFace(row.path,raw);
        if (face) {
          const target = 'runtime/src/host_faces.rs', source = 'upstream/host-faces/'+row.path;
          if (hostFaces.some(f=>f.specifier===pkg.name)) throw Error('Duplicate host face '+pkg.name);
          hostFaces.push({path:row.path,source,target,module:id,face,specifier:pkg.name,gitBlob:hash});
          output.set(source,raw);
          row.status='rust-host-emitted';row.ruleIds.push('host-entry');row.targets=[target];
          continue;
        }
      }
    }
    if (row.status === 'adapted-scope') {
      const binding = adapters.get(row.path);
      const source = 'upstream/adapters/' + row.path;
      output.set(source, raw);
      if (binding.projection || binding.glyphTarget || binding.browserModule || binding.browserHook) {
        const tree = ts.createSourceFile(row.path, raw.toString('utf8'), ts.ScriptTarget.Latest, true, row.path.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
        if (tree.parseDiagnostics.length) throw Error('Invalid TSX: ' + row.path);
        if (binding.projection) output.set(binding.projection.target, browserDeclarations(tree, binding.projection));
        if (binding.declarationTarget) {
          const declarations = clientDeclaration(row.path, raw.toString('utf8'));
          if (!declarations) throw Error('Unable to emit public client declarations: ' + row.path);
          output.set(binding.declarationTarget, declarations);
        }
        if (binding.browserHook) output.set(binding.browserHook.target, browserHook(tree, binding.browserHook, browserPackages, upstreamLock));
        if (binding.browserModule) output.set(binding.browserModule.target, browserModule(tree, binding.browserModule, browserPackages, upstreamLock));
        if (binding.glyphTarget) {
          const component = fileGlyphs(tree);
          compile(component, { filename: binding.glyphTarget, generate: 'client' });
          output.set(binding.glyphTarget, component);
        }
      }
      adapted.push({ ...binding, gitBlob: hash, source });
      row.targets = binding.targets;
      row.scope = binding.scope;
      for (const rule of binding.rules ?? []) if (!row.ruleIds.includes(rule)) row.ruleIds.push(rule);
      if (binding.verbatim) {
        if (binding.coverage!=='full' || binding.targets.length!==1 || !['client-preserved','style-preserved','retained-in-product'].includes(binding.verbatim)) throw Error('Invalid verbatim adapter: '+row.path);
        output.set(binding.targets[0],raw);
        row.status=binding.verbatim;
        row.verbatim=true;
      } else if (binding.coverage === 'full') row.status = 'integrated';
      continue;
    }
    if (row.analysis?.flags.includes('electron-webview-guest') &&
        ['try-rust', 'try-svelte', 'queued'].includes(row.status)) {
      row.status = 'requires-adapter';
      row.diagnostic = 'Electron guest creation or attachment requires a native webview adapter';
      continue;
    }
    if (row.track === 'ui' && row.status === 'queued' && row.path.includes('/src/') && /(?<!\.d)\.ts$/.test(row.path)) {
      clientSources.set(row.path, raw);
    }
    if (!['try-rust', 'try-svelte'].includes(row.status)) continue;
    const text = raw.toString('utf8');
    if (row.status === 'try-rust') {
      const sets = literalSets(row.path, text);
      if (sets?.length) {
        const module = 'set_' + hash.slice(0,12);
        const target = 'runtime/src/literal_sets/' + module + '.rs';
        const source = 'upstream/translated/' + module + '.ts';
        output.set(source, raw);
        output.set(target, literalSetModule(sets));
        stringSets.push({ path: row.path, gitBlob: hash, module, target, source, exports: sets.map(s => s.name) });
        row.status = 'rust-set-emitted'; row.targets = [target]; row.ruleIds.push('literal-set');
        continue;
      }
      nativeSources.set(row.path, raw);
      let model;
      try { model = parseModule(row.path, text, facade.config.compilerOptions); }
      catch (error) { row.status = 'requires-rule'; row.diagnostic = diagnostic(error, row.path); continue; }
      const exports = [...model.constants, ...model.functions].filter(n => n.exported);
      if (!exports.length) {
        row.status = 'no-public-runtime-value';
        if (contract && !contract.otherTypes) { row.status = 'rust-contract-emitted'; row.targets = [row.contractTarget]; }
        continue;
      }
      const previous = originals.get(row.path);
      const entry = previous ?? { path: row.path, gitBlob: hash, source: 'upstream/translated/' + id + '.ts', target: 'runtime/src/translated/' + id + '.rs' };
      if (entry.gitBlob !== hash) throw new Error('mismatched reference: ' + row.path);
      output.set(entry.source, raw);
      output.set(entry.target, renderRust(model));
      row.status = 'rust-emitted';
      row.completePublicSurface = !row.analysis.exportedTypes || contract?.otherTypes === false;
      row.targets = [entry.target];
      if (!previous) rust.push({ ...entry, module: id });
    } else {
      let component;
      try { component = svgComponent(row.path, text); }
      catch (error) { row.status = 'requires-adapter'; row.diagnostic = diagnostic(error, row.path); presentationSources.set(row.path,raw); continue; }
      const target = 'app/src/translated/' + id + '/' + component.name + '.svelte';
      compile(component.code, { filename: target, generate: 'client' });
      const source = 'upstream/translated/' + id + '.tsx';
      output.set(source, raw); output.set(target, component.code);
      svelte.push({ path: row.path, gitBlob: hash, source, target });
      row.status = 'svelte-emitted';
      row.targets = [target];
    }
}
for (const row of records) {
  if (row.track!=='runtime'||adapters.has(row.path)||row.status==='rust-host-emitted'||!row.path.endsWith('/src/index.ts')) continue;
  const bytes=typeSources.get(row.path), manifest=resourceInputs.get(row.path.replace(/\/src\/index\.ts$/,'/package.json'));
  if (!bytes || !manifest) continue;
  const pkg=JSON.parse(manifest.raw), main=pkg.exports?.['.'];
  if ((main?.default??main)!=='./lib/index.js') continue;
  const result=erasedHostFace(row.path,bytes);
  if (!result) continue;
  if (hostFaces.some(f=>f.specifier===pkg.name)) throw Error('Duplicate host face '+pkg.name);
  const target='runtime/src/host_faces.rs',source='upstream/host-faces/'+row.path;
  hostFaces.push({path:row.path,source,target,module:wireModuleId(row.path),...result,erased:true,specifier:pkg.name,gitBlob:row.blob});
  output.set(source,bytes);
  row.targets=[...new Set([...(row.targets??[]),target])]; row.ruleIds.push('host-entry');
  if (!result.publicTypes) {row.status='rust-host-emitted'; delete row.diagnostic;}
}
finishPhase('sourceInventoryAndInitialConversion');
output.set('runtime/src/host_faces.rs',nativeHostFaces(hostFaces));
const wireEligibleRecords = records.filter(r => ['runtime','shell'].includes(r.track) && typeSources.has(r.path) &&
  r.path.includes('/src/') && r.path.endsWith('.ts') && !r.path.endsWith('.d.ts'));
const nativePaths = new Set(wireEligibleRecords.map(row => row.path));
const lookupOwners = wireEligibleRecords.filter(r => lookupInput(r.path));
const lookups = nativeStringLookups(new Map(lookupOwners.map(r => [r.path,typeSources.get(r.path)])),
  new Map(lookupOwners.map(r => [r.path,r])));
const styleTargets=new Map();
for(const [path,raw] of styleFiles){
  if(!path.endsWith('.css'))continue;
  const dependencies=styleDependencies(path,raw.toString(),styleFiles);
  if(dependencies&&!dependencies.some(p=>p.endsWith('.css')))styleTargets.set(path,'app/src/ported/'+path);
}
const styleTypeSources=stylesheetCandidates(typeSources);
const styleTypeConfigs=readSources(tracked.filter(r=>styleConfigInput(r.path)));
const cssTypes=stylesheetDeclarations({sources:styleTypeSources,configs:styleTypeConfigs,styles:styleTargets,tracked:new Map(records.map(r=>[r.path,r]))});
const browsePickerLocalePath = 'packages/client/ui-directory-picker-browse/src/client/index.ts';
const browsePickerLocaleTarget = 'app/src/browse-directory-locales.js';
const browsePickerLocaleSource = ts.createSourceFile(browsePickerLocalePath,
  typeSources.get(browsePickerLocalePath).toString('utf8'), ts.ScriptTarget.Latest, true);
const browsePickerLocales = embeddedLocaleDictionaries(browsePickerLocaleSource, 'dictionaries');
const browsePickerViewPath = 'packages/client/ui-directory-picker-browse/src/client/DirectoryBrowser.tsx';
const browsePickerViewTarget = 'app/src/browse-directory-entries.js';
const browsePickerViewSource = ts.createSourceFile(browsePickerViewPath,
  typeSources.get(browsePickerViewPath).toString('utf8'), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
const browsePickerEntries = browserDeclarations(browsePickerViewSource, {
  declarations:['visibleEntries'],exports:['visibleEntries'],
});
if (!firstPassOnly) {
  verifyElectronCleanupOwners(typeSources, readMountedArtifact);
  if (!holdsBrowserPreloadOwners(readMountedArtifact)) {
    throw Error('The mounted browser preload owners or registration changed');
  }
}
if(firstPassOnly){
  const {writeFirstPass}=await import('./first-pass.mjs');
  const additional=new Map(),support=new Map(cssTypes.files);
  function addSource(path,target,code,kind){
    if(!['rust','svelte','browser-js'].includes(kind))throw Error('Unknown first-pass output type for '+path);
    if(!additional.has(path))additional.set(path,new Map());
    const artifacts=additional.get(path);
    const prior=artifacts.get(target);
    if(prior&&prior.code!==code)throw Error('Conflicting first-pass rule output: '+target);
    artifacts.set(target,{kind,code});
  }
  for(const [path,wire] of wireCatalog(nativePaths,typeSources,typePackages,branded,nativePaths,nativeDomains)){
    addSource(path,'runtime/src/wire_records/'+wireModuleId(path)+'.rs',wire.code,'rust');
  }
  addSource(ringSource,ringTarget,jobOutputRing(typeSources.get(ringSource)),'rust');
  addSource(pumpSource,pumpTarget,jobOutputPump(typeSources.get(pumpSource)),'rust');
  addSource(jobsSource,jobsTarget,localJobRecords(typeSources.get(jobsSource)),'rust');
  addSource(eventsSource,eventsTarget,localJobEvents(typeSources.get(eventsSource)),'rust');
  addSource(sqliteAppendSource,sqliteAppendTarget,sqliteSessionAppend(typeSources),'rust');
  addSource(bufferSource,bufferTarget,sqliteLiveBuffer(typeSources),'rust');
  addSource(recoverySource,recoveryTarget,sqliteRecovery(typeSources.get(recoverySource)),'rust');
  addSource(coldWriterSource,coldWriterTarget,sqliteColdWriter(typeSources),'rust');
  addSource(vacuumSource,vacuumTarget,sqliteCompaction(typeSources),'rust');
  const triggerFiles=transcriptTriggerFiles(typeSources);
  for(const path of triggerSources)for(const target of triggerTargets(path)){
    if(target.endsWith('.d.ts'))continue;
    addSource(path,target,triggerFiles.get(target),target.endsWith('.svelte')?'svelte':'browser-js');
  }
  const actions=transcriptActionFiles(typeSources);
  for(const path of actionSources)for(const target of actionTargets(path)){
    if(target.endsWith('.d.ts'))continue;
    addSource(path,target,actions.get(target),target.endsWith('.svelte')?'svelte':'browser-js');
  }
  addSource(feedProvider,feedTarget,desktopFeedContract(typeSources.get(feedProvider),typeSources.get(feedCoordinator)),'rust');
  addSource(feedProvider,updaterTarget,verifyUpdaterInput(readFileSync(resolve(root,updaterInput)),upstreamLock),'rust');
  addSource(feedCoordinator,downloadTarget,verifyDownloadInputs(readFileSync(resolve(root,updaterInput)),readFileSync(resolve(root,providerInput)),readFileSync(resolve(root,nsisInput)),upstreamLock),'rust');
  addSource(journalSource,journalTarget,desktopUpdateJournal(typeSources.get(journalSource),typeSources.get(journalMain)),'rust');
  addSource(scheduleSource,scheduleTarget,desktopUpdateSchedule(typeSources.get(scheduleSource),typeSources.get(durationSource)),'rust');
  addSource(policySource,policyTarget,desktopMandatoryPolicy(typeSources.get(policySource)),'rust');
  addSource(historicalInputSource,historicalInputTarget,historicalInputContract(typeSources.get(historicalInputSource)),'rust');
  addSource(systemMessageSource,systemMessageTarget,systemMessageContract(typeSources),'rust');
  addSource(messageOwnerSource,messageOwnerTarget,messageOwnerContract(typeSources),'rust');
  addSource(retiredSyntaxSource,retiredSyntaxTarget,retiredSyntaxContract(typeSources),'rust');
  addSource(bootPatchInputsSource,bootPatchInputsTarget,bootPatchInputsContract(typeSources),'rust');
  addSource(platformMetadataSource,platformMetadataTarget,platformMetadataContract(typeSources.get(platformMetadataSource)),'rust');
  addSource(toolResultSource,toolResultTarget,toolResultContract(typeSources),'rust');
  addSource(configurationMain,configurationTarget,desktopConfigurationPrompt(typeSources.get(configurationMain),typeSources.get(configurationCopy)),'rust');
  addSource(desktopDevtoolsSource,desktopDevtoolsTarget,desktopDevtoolsContract(typeSources.get(desktopDevtoolsSource)),'rust');
  addSource(desktopMainFailureSource,desktopMainFailureTarget,desktopMainFailureContract(typeSources.get(desktopMainFailureSource)),'rust');
  addSource(desktopProtocolSource,desktopProtocolTarget,desktopProtocolContract(typeSources.get(desktopProtocolSource)),'rust');
  addSource(primaryPath,contextMenuContractTarget,desktopContextMenu(typeSources.get(primaryPath)),'rust');
  addSource(guideBodyPath,'app/src/GuideMoreMenu.svelte',guideMoreMenu(typeSources.get(guideBodyPath)),'svelte');
  addSource(browsePickerLocalePath,browsePickerLocaleTarget,browsePickerLocales,'browser-js');
  addSource(browsePickerViewPath,browsePickerViewTarget,browsePickerEntries,'browser-js');
  addSource(quotaNoticeSource,quotaNoticeTarget,quotaNoticeEvent(typeSources.get(quotaNoticeSource)),'browser-js');
  addSource(quotaHostSource,quotaHostTarget,quotaNoticeHost(typeSources.get(quotaHostSource)),'svelte');
  const statistics=statisticsFiles(typeSources);
  for(const source of statisticsSources)for(const target of statisticsTargets(source)){
    if(!target.endsWith('.d.ts'))addSource(source,target,statistics.get(target),target.endsWith('.svelte')?'svelte':'browser-js');
  }
  const rowMarquee = rowMarqueeFiles(typeSources);
  for (const source of rowMarqueeSources) for (const target of rowMarqueeTargets(source)) {
    if (!target.endsWith('.d.ts')) addSource(source, target, rowMarquee.get(target), target.endsWith('.svelte') ? 'svelte' : 'browser-js');
  }
  for (const [target, code] of trajectoryTokenRowsFiles(typeSources.get(trajectoryTableSource))) {
    addSource(trajectoryTableSource,target,code,'svelte');
  }
  for (const [target, code] of trajectoryTimingFiles(typeSources.get(timingSource))) {
    addSource(timingSource,target,code,'browser-js');
  }
  for (const [target, code] of trajectoryRequestNumbersFiles(typeSources.get(trajectoryUsageViewSource))) {
    addSource(trajectoryUsageViewSource,target,code,'browser-js');
  }
  const localized=nativeTextTables(typeSources,{eligible:nativePaths,packages:typePackages,registries:{nativeContracts},rustSources:output});
  for(const row of localized.modules.values())addSource(row.path,row.target,localized.files.get(row.target),'rust');
  support.set('runtime/src/native_text_tables/mod.rs',localized.files.get('runtime/src/native_text_tables/mod.rs'));
  support.set('runtime/src/native_text_tables/support.rs',readFileSync(resolve(root,'runtime/src/native_text_tables/support.rs')));
  for(const row of lookups.rows)addSource(row.path,row.target,lookups.files.get(row.target),'rust');
  const packageMeta=lookups.rows.find(row=>row.path===displayTextPath);
  addSource(packageMeta.path,'runtime/src/package_icon_policy.rs',iconTableContract(packageMeta,typeSources.get(packageMeta.path)),'rust');
  addSource(displayTextPath,displayTextTarget,packageDisplayText(typeSources.get(displayTextPath),typeSources.get(displayProfilePath)),'rust');
  support.set('runtime/src/string_lookups/mod.rs',lookups.files.get('runtime/src/string_lookups/mod.rs'));
  support.set('runtime/src/string_table.rs',readFileSync(resolve(root,'runtime/src/string_table.rs')));
  const pathOwners=records.filter(isPathOwner);
  const pathSources=new Map(pathOwners.map(r=>[r.path,typeSources.get(r.path)]));
  const draftPaths=nativePathDrafts(pathSources,new Map(pathOwners.map(r=>[r.path,r])));
  for(const [path,entry] of draftPaths.modules)addSource(path,entry.target,entry.rust,'rust');
  for(const target of ['runtime/src/native_path_expressions/mod.rs','runtime/src/native_path_expressions/operations.rs'])support.set(target,draftPaths.files.get(target));
  support.set('runtime/src/native_path_ops.rs',readFileSync(resolve(root,'runtime/src/native_path_ops.rs')));
  const views=firstPassViews({records,sources:typeSources,styleFiles,packages:typePackages,paths:clientPaths,
    libraries:browserLibraries(upstreamLock,browserPackages),svelte,initial:output,presentation:presentationTypes(root,upstreamLock,browserPackages),
    controlRuntime:readFileSync(resolve(root,'app/src/primitives/control-dom.js'))});
  const projections=multiInputProjections(typeSources,nativePaths);
  const modules=[];
  for(const [path,entry] of projections.modules){
    const id=wireModuleId(path);
    modules.push('pub mod '+id+';');
    addSource(path,'runtime/src/multi_input_projections/'+id+'.rs',entry.rust,'rust');
  }
  support.set('runtime/src/multi_input_projections/mod.rs',[projections.support,...modules,''].join('\n'));
  const result=writeFirstPass({root,revision:baseline.revision,records,sources:typeSources,initial:output,additional,support,views,stylesheetOwners:cssTypes.owners});
  finishPhase('sourceLocalOutput');
  console.log(json({...result,timingsSeconds}));
  process.exit(0);
}
output.set(nativeGatewayTarget, withNativeDocumentStream(output.get(nativeGatewayTarget)));
output.set('runtime/src/launch_environment/contract.rs',launchContract(typeSources));
output.set('runtime/src/atomic_policy.rs', atomicPolicy(typeSources.get('packages/util/atomic-write/src/index.ts').toString()));
output.set('runtime/src/drag_resource_contract.rs', dragResourceContract(typeSources));
output.set('runtime/src/file_address_contract.rs', fileAddressContract(typeSources.get(addressSource)));
for (const [target, code] of fileDragContract(typeSources, browserPackages['node_modules/mime'], upstreamLock)) output.set(target, code);
for(const [target,code] of attachmentViews(typeSources)) {
  if(target.endsWith('.svelte')) compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
const checkMarkdownPin=markdownPins(upstreamLock,browserPackages);
for(const path of markdownSources) output.set(markdownTarget(path),markdownView(path,typeSources.get(path),checkMarkdownPin));
for(const [target,code] of transcriptTriggerFiles(typeSources)){
  if(target.endsWith('.svelte'))compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
for(const [target,code] of transcriptActionFiles(typeSources)){
  if(target.endsWith('.svelte'))compile(code,{filename:target,generate:'client'});
  if(target.endsWith('.svelte.js'))compileModule(code,{filename:target,generate:'client'});
  output.set(target,code);
}
for(const [target,code] of transcriptFeedbackFiles(typeSources)) output.set(target,code);
for(const [target,code] of transcriptPromptFiles(typeSources)){
  if(target.endsWith('.svelte'))compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
for(const [target,bytes] of readBlockDeclarations(typeSources)) output.set(target,bytes);
output.set('runtime/src/profile_contracts.rs', profileContracts(typeSources, browserPackages['node_modules/semver'], upstreamLock));
output.set('runtime/src/dump_contracts.rs', dumpContracts(typeSources, browserPackages, upstreamLock));
output.set('runtime/src/sqlite_sessions/derived_contract.rs',sessionDerivations(typeSources.get(derivationsPath)));
output.set('runtime/src/shortcut_contract.rs', shortcutContract(typeSources));
output.set('app/src/main-key-router.js',shortcutInput(typeSources));
const quit=await desktopQuitContract(typeSources);
output.set('runtime/src/desktop_task_contract.rs',quit.rust);
output.set('desktop/src/quit_copy.rs',quit.copy);
output.set(admissionTarget,updateAdmissionContract(typeSources.get(admissionSource)));
output.set(ringTarget,jobOutputRing(typeSources.get(ringSource)));
output.set(pumpTarget,jobOutputPump(typeSources.get(pumpSource)));
output.set(jobsTarget,localJobRecords(typeSources.get(jobsSource)));
output.set(eventsTarget,localJobEvents(typeSources.get(eventsSource)));
output.set(sqliteAppendTarget,sqliteSessionAppend(typeSources));
output.set(bufferTarget,sqliteLiveBuffer(typeSources));
output.set(recoveryTarget,sqliteRecovery(typeSources.get(recoverySource)));
output.set(coldWriterTarget,sqliteColdWriter(typeSources));
output.set(vacuumTarget,sqliteCompaction(typeSources));
output.set('runtime/src/desktop_locale_contract.rs',desktopLocaleContract(typeSources));
output.set('runtime/src/desktop_recovery_contract.rs',desktopRecoveryContract(typeSources));
output.set(crashReportTarget,crashReportContract(typeSources));
for (const [target, code] of rendererDiagnosticFiles(typeSources)) output.set(target, code);
output.set('runtime/src/desktop_ownership_contract.rs',desktopProfileOwnership(typeSources));
output.set('runtime/src/desktop_user_data_contract.rs',userDataSwitch(typeSources));
output.set('runtime/src/desktop_update.rs',desktopUpdatePresentation(typeSources));
output.set('runtime/src/desktop_settings_contract.rs',desktopSettingsContract(typeSources)+configurationFailureContract(typeSources));
const windowHost=desktopWindowContract(typeSources);
output.set(contextMenuContractTarget,desktopContextMenu(typeSources.get(primaryPath)));
output.set('desktop/src/shell_window_contract.rs',windowHost.rust);
output.set('desktop/src/primary_platform.js',windowHost.platform);
output.set('desktop/src/primary_fullscreen.js',windowHost.fullscreen);
output.set('desktop/src/shell_tray_contract.rs',await desktopTrayContract(typeSources,git(['show',baseline.revision+':apps/desktop/scripts/electron-builder-config.mjs']).toString()));
output.set('runtime/src/guest_key_policy.rs',nativeShortcutPolicy(typeSources));
output.set('app/src/workspace-add-shortcut.js',workspaceAddShortcut(typeSources));
output.set('app/src/product-locale.js',shortcutLocale(typeSources));
const nativeShortcut = adapters.get('packages/client/shortcuts/src/client/native.ts').browserModule;
output.set(nativeShortcut.target,nativeShortcutTarget(typeSources,nativeShortcut));
const shortcutChannels = shortcutIpc(typeSources);
output.set('desktop/src/shortcut_ipc.rs',shortcutChannels.rust);
output.set('app/src/shortcut-ipc.js',shortcutChannels.js);
const documentPin=markdownPins(upstreamLock,browserPackages,'packages/client/ui-sidebar-documentpreview');
for(const name of ['clsx','yaml','pdfjs-dist','@fortune-sheet/core','exceljs','papaparse','fast-xml-parser','fflate','xlsx','dompurify']) documentPin(name);
output.set(officePreviewTarget,officePreviewContract(typeSources));
output.set(officeProfileTarget,officeProfileSchema(typeSources));
output.set(workspaceFilesTarget,workspaceFilesContract(typeSources));
for (const [target, sources, convert] of [
  [welcomeWindowTarget,welcomeWindowSources,welcomeWindowContract],
  [welcomePreloadTarget,welcomeWindowSources,welcomePreload],
  [desktopWelcomeRuntimeTarget,desktopWelcomeRuntimeSources,desktopWelcomeRuntimeContract],
  [hostStreamTarget, hostStreamSources, hostStreamContract],
  [backendControllerTarget, backendControllerSources, backendControllerContract],
  [backendDiagnosticTarget, backendDiagnosticSources, backendDiagnosticContract],
  [reportJobTarget, reportJobSources, reportJobContract],
  [operationHistoryTarget, operationHistorySources, operationHistoryContract],
  [operationJournalTarget, operationJournalSources, operationJournalContract],
  [localWatchTarget, localWatchSources, localWatchContract],
  [workspaceListTarget, workspaceListSources, workspaceListContract],
  [workspaceSearchTarget, workspaceSearchSources, workspaceSearchContract],
  [workspaceChangesTarget, workspaceChangesSources, workspaceChangesContract],
]) {
  const inputs = new Map(sources.map(path => [path, typeSources.get(path) ?? git(['show', baseline.revision + ':' + path])]));
  output.set(target, convert(inputs, upstreamLock));
}
const injectionInputs = new Map(indexInjectionSources.map(path => [path, typeSources.get(path) ?? git(['show', baseline.revision + ':' + path])]));
for (const [sources, convert] of [[welcomeFlowSources,welcomeFlowFiles],[desktopWelcomeUiSources,desktopWelcomeUiFiles]]) {
  const inputs = new Map(sources.map(path => [path, typeSources.get(path) ?? git(['show', baseline.revision + ':' + path])]));
  for (const [target, bytes] of convert(inputs)) output.set(target, bytes);
}
output.set(indexInjectionTarget,indexInjectionContract(injectionInputs,baseline.revision));
output.set(indexInjectionThemeTarget,indexInjectionTheme(injectionInputs));
output.set('app/src/boot.js',desktopWebEntry(typeSources.get(desktopWebEntrySource)));
const startupInputs = new Map(clientStartupSources.map(path => [path, typeSources.get(path) ?? git(['show', baseline.revision + ':' + path])]));
output.set('app/brand-font-license.mjs',desktopBrandFontLicense(startupInputs.get(desktopWebViteSource)));
for (const [target, code] of clientStartupFiles(startupInputs)) output.set(target, code);
output.set(officeKitEngineTarget,officeKitEngineContract(new Map(officeKitEngineSources.map(path => [
  path, typeSources.get(path) ?? (path === 'pnpm-lock.yaml' ? upstreamLock : git(['show',baseline.revision + ':' + path])),
]))));
output.set('app/spreadsheet-patches/manifest.json',spreadsheetPatchManifest(upstreamLock,path=>git(['show',baseline.revision+':'+path]),browserPackages));
output.set('app/spreadsheet-resources.mjs',spreadsheetResources(typeSources.get(documentBuildSource)));
output.set('app/pdf-resources.mjs',documentPdfBuild(typeSources.get(documentBuildSource)));
for(const [path, code] of [...documentViews(typeSources), ...documentRegistration(typeSources), ...spreadsheetViews(typeSources), ...contextMenuViews(typeSources), ...workspaceBrowserViews(typeSources)]) {
  if(path.endsWith('.svelte')) compile(code,{filename:path,generate:'client'});
  output.set(path,code);
}
const guestViews = browserViews(typeSources);
for (const [path, code] of Object.entries(dockLayoutAdapters(typeSources))) output.set(path, code);
output.set('app/src/sidebar-tab-info.js', sidebarTabInfo(typeSources));
output.set('app/src/sidebar-popup-destination.js', sidebarPopupDestination(typeSources));
output.set('app/src/client-modules/packages/client/ui-dockkit/src/client/index.js', dockEngineExports(typeSources));
output.set('app/src/sidebar-browser-plugin.js', sidebarBrowserPlugin(typeSources));
for (const [file, code] of [['BrowserChrome', guestViews.chrome], ['BrowserTitle', guestViews.title], ...Object.entries(guestViews.guide)]) {
  const path = 'app/src/' + file + '.svelte';
  compile(code, {filename: path, generate: 'client'});
  output.set(path, code);
}
output.set('desktop/src/external_window_contract.rs', externalWindowPolicy(typeSources));
output.set(catalogTarget,browserErrorCatalog(root,upstreamLock,typeSources.get(frameSource).toString('utf8')));
const browserContract = desktopBrowserContract(typeSources);
output.set('desktop/src/browser_guest_contract.rs', browserContract.rust);
output.set('app/src/browser-ipc.js', browserContract.ipc);
output.set('app/src/browser-bridge.js', desktopBrowserBridge(typeSources));
output.set('runtime/src/module_graph_contract.rs',graphContract(typeSources.get(moduleRegistryPath)));
output.set('app/src/module-queue.js',moduleQueue(typeSources.get(moduleRegistryPath),baseline.revision));
bootStateTypes(typeSources,output);
const lifecycle = rendererLifecycle(typeSources);
output.set('app/src/desktop-renderer.js',lifecycle.plugin);
output.set('app/src/renderer-lifecycle.js',lifecycle.lifecycle);
output.set('app/src/renderer-viewport.js',lifecycle.viewport);
const slots=rendererSlotSources(typeSources);
output.set('app/src/client-modules/packages/client/ui-slots/src/client/index.js',slots.core);
output.set('app/src/slot-assembly.js',slots.app);
output.set('app/src/slot-assembly.d.ts',slots.declaration);
output.set('app/src/root-slot-registry.js',slots.bridge);
output.set('app/src/root-slot-contract.js',slots.contract);
output.set('app/src/slot-dispatch.js',slotDispatch(typeSources));
output.set('app/src/slot-bindings.js',slotBindings(typeSources));
output.set('app/src/factory-outlet.js',factoryOutlet(typeSources));
for (const [file,code] of settingsRoot(typeSources.get(settingsRootPath).toString())) {
  if (file.endsWith('.svelte')) compile(code,{filename:file,generate:'client'});
  output.set(file,code);
}
output.set('app/src/component-menu.js',componentMenu(typeSources));
output.set(...popupTypes(typeSources));
for(const [file,code] of popupViews(typeSources)){
  if(file.endsWith('.svelte')) compile(code,{filename:file,generate:'client'});
  if(file.endsWith('.svelte.js')) compileModule(code,{filename:file,generate:'client'});
  output.set(file,code);
}
const menuContent = entryMenu(typeSources);
compile(menuContent,{filename:'EntryMenuContent.svelte',generate:'client'});
output.set('app/src/EntryMenuContent.svelte',menuContent);
output.set('app/src/guide-slots.js',guideSlots(typeSources));
output.set(feedTarget,desktopFeedContract(typeSources.get(feedProvider),typeSources.get(feedCoordinator)));
output.set(updaterTarget,verifyUpdaterInput(readFileSync(resolve(root,updaterInput)),upstreamLock));
output.set(downloadTarget,verifyDownloadInputs(readFileSync(resolve(root,updaterInput)),readFileSync(resolve(root,providerInput)),readFileSync(resolve(root,nsisInput)),upstreamLock));
output.set(journalTarget,desktopUpdateJournal(typeSources.get(journalSource),typeSources.get(journalMain)));
output.set(scheduleTarget,desktopUpdateSchedule(typeSources.get(scheduleSource),typeSources.get(durationSource)));
output.set(policyTarget,desktopMandatoryPolicy(typeSources.get(policySource)));
output.set(historicalInputTarget,historicalInputContract(typeSources.get(historicalInputSource)));
output.set(configurationTarget,desktopConfigurationPrompt(typeSources.get(configurationMain),typeSources.get(configurationCopy)));
output.set(desktopDevtoolsTarget,desktopDevtoolsContract(typeSources.get(desktopDevtoolsSource)));
output.set(desktopMainFailureTarget,desktopMainFailureContract(typeSources.get(desktopMainFailureSource)));
output.set(desktopProtocolTarget,desktopProtocolContract(typeSources.get(desktopProtocolSource)));
const guideMenuTarget='app/src/GuideMoreMenu.svelte';
const guideMenuCode=guideMoreMenu(typeSources.get(guideBodyPath));
compile(guideMenuCode,{filename:guideMenuTarget,generate:'client'});
output.set(guideMenuTarget,guideMenuCode);
for (const [name, code] of Object.entries(guideCards(typeSources))) {
  const target = 'app/src/' + name;
  if (name.endsWith('.svelte')) compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
output.set('runtime/src/session_lease_contract.rs',sessionLease(typeSources));
output.set('runtime/src/projection_fold_contract.rs', projectionFolds(typeSources));
output.set('runtime/src/projection_view_contract.rs',projectionViews(typeSources));
output.set('runtime/src/projection_cache_contract.rs',cacheDomainContract(typeSources));
output.set('runtime/src/documents_contract.rs',directoryContract(typeSources));
output.set('runtime/src/session_artifacts.rs',sessionArtifacts(typeSources));
const sql = sessionSql(typeSources, new Set([...resourceInputs.keys()].filter(path=>path.startsWith(sqlPrefix))));
output.set('runtime/src/session_sql.rs',sql.code);
output.set('runtime/src/sqlite_storage_contract.rs',storageSql(typeSources));
const resources = packageResources(resourceInputs, output, sql.paths);
output.set(installedCliTarget,installedCliEntry(typeSources.get(installedCliSource),JSON.parse(resourceInputs.get('apps/cli/package.json').raw)));
output.set(commandCopyTarget,commandCopy(typeSources.get(commandCopySource)));
output.set(startupBoundaryTarget,startupBoundary(typeSources.get(startupBoundarySource)));
output.set(desktopRuntimeTarget, nativeDesktopRelease(typeSources, JSON.parse(resourceInputs.get('apps/desktop/package.json').raw),
  output.get(resources.index), output.get(resources.data)));
const byPath = new Map(records.map(row => [row.path, row]));
const desktopReleaseInputs = desktopRuntimeInputs.map(path => {
  const source = 'upstream/desktop-release/' + path;
  output.set(source, typeSources.get(path));
  return {path, gitBlob: byPath.get(path).blob, source};
});
const data = dataGraph(nativeSources);
const needed = new Set([...data.keys()].filter(p => byPath.get(p).status === 'requires-rule'));
for (const path of needed) for (const dep of Object.values(data.get(path).imports)) needed.add(dep);
for (const path of [...needed].sort()) {
  const row = byPath.get(path), raw = nativeSources.get(path), entry = data.get(path);
  const id = 'port_' + basename(path).split('.')[0].toLowerCase().replace(/[^a-z0-9_]/g, '_') + '_' + createHash('sha256').update(path).digest('hex').slice(0,12);
  const target = 'runtime/src/data_modules/' + id + '.rs', source = 'upstream/translated/' + id + '.ts';
  output.set(source, raw); output.set(target, entry.code);
  dataModules.push({ path, gitBlob:row.blob, source, target, module:id, exports:entry.exports, imports:entry.imports });
  if (row.status === 'requires-rule') {
    row.completePublicSurface = !row.analysis.exportedTypes || (row.contractTarget && completeContracts.has(path)) || false;
    row.status = 'rust-data-emitted'; delete row.diagnostic;
  }
  row.ruleIds.push('native-data');
  row.targets = [...(row.targets ?? []), target];
}
function retainStyle(path, dependencies) {
  const row = byPath.get(path);
  if (row.status === 'style-preserved') return;
  const target = 'app/src/ported/' + path;
  output.set(target, styleFiles.get(path));
  row.targets = [target]; row.status = 'style-preserved';
  row.ruleIds.push('browser-style');
  styles.push({path, target, dependencies, gitBlob: row.blob});
}
for (const [path, raw] of styleFiles) {
  if (!path.endsWith('.css')) continue;
  const refs = styleDependencies(path, raw.toString('utf8'), styleFiles);
  if (!refs || refs.some(p => p.endsWith('.css'))) continue;
  if (path.endsWith('/brand-font.css')) refs.push('packages/client/ui-theme/src/styles/Montserrat-OFL.txt');
  for (const file of refs) retainStyle(file, []);
  retainStyle(path, refs);
}
for (const binding of adapted.filter(row => row.styleMetadata)) {
  const pkg = [...typePackages.entries()].find(([,pkg]) => binding.path.startsWith(pkg.root + '/'));
  if (!pkg) throw Error('No package for style metadata: ' + binding.path);
  const tree = ts.createSourceFile(binding.path,typeSources.get(binding.path).toString('utf8'),ts.ScriptTarget.Latest,true);
  binding.styleOwner = {name:pkg[0],root:pkg[1].root};
  output.set(binding.styleMetadata,moduleStyles(tree,pkg[0],pkg[1].root,styleFiles));
}
for(const [target,bytes] of cssTypes.files)output.set(target,bytes);
const retainedStyles = new Set(styles.map(row => row.path));
const controlComponents=[];
const publicControls=controlPublicExports(typeSources.get(controlIndex).toString('utf8'));
output.set(controlIndexTarget,publicControls.code+popupPublicExports(typeSources.get(controlIndex),controlIndexTarget));
const controlIcons=new Set(iconModules.flatMap(module=>module.components.map(icon=>icon.name)));
const clientVersion=JSON.parse(git(['show',baseline.revision+':package.json']).toString()).version;
if (typeof clientVersion !== 'string' || !clientVersion || /[\r\n\0]/.test(clientVersion)) {
  throw Error('Invalid pinned desktop client build version');
}
output.set('desktop/client-build-version.txt', clientVersion + '\n');
const shellBuildEnvironment={DSH_CLIENT_VERSION:clientVersion,DSH_CLIENT_COMMIT_HASH:baseline.revision.slice(0,7),
  DSH_CLIENT_GIT_DIRTY:undefined,DSH_CLIENT_TITLE:undefined};
for (const [target,code] of [...shellViews(typeSources,shellBuildEnvironment),...themeViews(typeSources)]) {
  if (target.endsWith('.svelte')) compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
output.set(browsePickerLocaleTarget,browsePickerLocales);
output.set(browsePickerViewTarget,browsePickerEntries);
for (const [target,code] of connectionTypes(typeSources)) output.set(target,code);
const settingsComponents=[];
for(const path of settingsViews) {
  const source='upstream/adapters/'+path;
  const result=settingsViewModule(path,output.get(source).toString(),{styles:retainedStyles,icons:controlIcons,version:clientVersion});
  const row=byPath.get(path), targets=[...result.output.keys()];
  if(row.targets.length!==targets.length || targets.some(t=>!row.targets.includes(t))) throw Error('Settings targets differ: '+path);
  for(const [target,code] of result.output) {
    if(target.endsWith('.svelte')) compile(code,{filename:target,generate:'client'});
    output.set(target,code);
  }
  if(!result.hasPublicTypes) row.status='svelte-emitted';
  settingsComponents.push({path,source,facade:result.facade,exports:result.exports,targets,gitBlob:row.blob});
}
for(const [path,target] of controlSources) {
  const binding=adapters.get(path);
  if(!binding?.targets.includes(target)) throw Error('Unregistered control '+path);
  const source='upstream/adapters/'+path;
  const result=controlComponent(path,output.get(source).toString('utf8'),retainedStyles,controlIcons,publicControls.owners);
  compile(result.code,{filename:target,generate:'client'});
  output.set(target,result.code);
  controlComponents.push({path,source,target,name:result.name,dependencies:result.dependencies,gitBlob:byPath.get(path).blob});
}
for (const [path, raw] of presentationSources) {
  let result;
  try { result = presentationComponent(path, raw.toString('utf8'), retainedStyles); }
  catch (error) { if (error.message !== 'component requires another presentation rule') throw error; continue; }
  const row = byPath.get(path);
  const target = 'app/src/ported/' + path.replace(/\.tsx$/, '.svelte');
  const source = 'upstream/presentation/' + path;
  compile(result.code,{filename:target,generate:'client'});
  output.set(source,raw); output.set(target,result.code);
  presentations.push({path,gitBlob:row.blob,name:result.name,target,source,props:result.props,styles:result.styles});
  row.status = 'svelte-emitted'; row.targets = [target];
  row.ruleIds.push('presentation-component'); delete row.diagnostic;
}
const uiProjections = [];
const knownViews = new Map();
function registerView(path,name,target) {
  if (!knownViews.has(path)) knownViews.set(path,new Map());
  knownViews.get(path).set(name,target);
}
for (const view of [...svelte,...presentations])
  registerView(view.path,view.name ?? posix.basename(view.target,'.svelte'),view.target);
for (const entry of iconModules) for (const view of entry.components) registerView(entry.path,view.name,view.target);
for (const [name,owner] of publicControls.owners) {
  const target=publicControls.targets.get(owner);
  registerView(controlIndex,name,target);
  registerView(owner,posix.basename(owner,'.tsx'),target);
}
const resolveUiPath=clientResolver(typeSources,typePackages,clientPaths);
const publicTree=ts.createSourceFile(controlIndex,typeSources.get(controlIndex).toString(),ts.ScriptTarget.Latest,false);
const stars=publicTree.statements.filter(s=>ts.isExportDeclaration(s) && !s.isTypeOnly && !s.exportClause);
if (stars.length===1 && resolveUiPath(stars[0].moduleSpecifier.text,controlIndex)===iconPath) {
  const explicit=new Set();
  for (const s of publicTree.statements) {
    if (s.name) explicit.add(s.name.text);
    if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) explicit.add(d.name.getText(publicTree));
    if (ts.isExportDeclaration(s)) for (const e of s.exportClause?.elements ?? []) explicit.add(e.name.text);
  }
  for (const [name,target] of knownViews.get(iconPath) ?? [])
    if (name!=='default' && !explicit.has(name)) registerView(controlIndex,name,target);
}
function resolveViewPath(parent,spec) {
  let path=resolveUiPath(spec,parent);
  if (!path && /^\.{1,2}\//.test(spec)) {
    const base=posix.join(posix.dirname(parent),spec);
    path=[base,base.replace(/\.js$/i,'.tsx'),base+'.tsx',base+'/index.tsx'].find(p=>byPath.has(p));
  }
  return path;
}
finishPhase('adaptersAndResources');
const browserCandidates = new Map([...typeSources].filter(([path]) =>
  path.includes('/src/') && path.endsWith('.ts') && !path.endsWith('.d.ts') &&
  !byPath.get(path).analysis?.flags.includes('electron-webview-guest')));
// A shared host helper can also be a concrete import of a reviewed browser adapter.
const sharedTyped = new Set(), sharedValues = new Set();
for (const {browserModule} of adapters.values()) {
  if (!browserModule) continue;
  for (const link of Object.values(browserModule.imports ?? {})) {
    const target=posix.join(posix.dirname(browserModule.target),link);
    const typed=target.startsWith('app/src/ported/') && target.endsWith('.ts');
    if (!typed && !(target.startsWith('app/src/client-modules/') && target.endsWith('.js'))) continue;
    const path=typed ? target.slice('app/src/ported/'.length) : target.slice('app/src/client-modules/'.length).replace(/\.js$/,'.ts');
    if (hostPaths.has(path) && browserCandidates.has(path)) (typed?sharedTyped:sharedValues).add(path);
  }
}
const browserLibraryLock = {path:'pnpm-lock.yaml',gitBlob:byPath.get('pnpm-lock.yaml').blob,source:'upstream/browser-dependencies/pnpm-lock.yaml'};
output.set(browserLibraryLock.source,upstreamLock);
const readEditorPatch=file=>output.get('app/editor-patches/'+file);
const editorPatches=editorPatchManifest(upstreamLock,browserPackages,readEditorPatch);
applyPackagePatches(root,editorPatches,readEditorPatch);
output.set('app/editor-patches/manifest.json',json(editorPatches));
const libraries=browserLibraries(upstreamLock,browserPackages);
for (const {path, dependencies, links, external} of clientModules(browserCandidates, typePackages, [...clientSources.keys(),...sharedTyped],clientPaths,libraries)) {
  const row = byPath.get(path), raw = browserCandidates.get(path);
  const target = 'app/src/ported/' + path;
  const linked = linkClientSource(path,raw.toString('utf8'),links);
  if (output.has(target) && !Buffer.from(output.get(target)).equals(Buffer.from(linked))) throw Error('Conflicting browser targets: ' + target);
  output.set(target,linked);
  const entry = {path,gitBlob:row.blob,target,dependencies,...(external && {external})};
  if (Object.keys(links).length) {
    entry.links = links;
    entry.source = 'upstream/client/' + path;
    output.set(entry.source,raw);
  }
  if (['artwork.ts', 'props.ts'].some(name => path === iconPath.replace('index.tsx', name))) {
    output.set('upstream/adapters/' + path,raw);
  }
  client.push(entry);
  if (!clientSources.has(path)) {
    if (hostPaths.has(path)) row.browserTargets = [target];
    continue;
  }
  row.status = 'client-preserved';
  row.targets = [target];
  row.ruleIds.push('browser-typescript');
}
const browserValues = [], browserTypes = [];
// Every queued UI TypeScript module can enter the same closed-graph pass.
// Components, native code and previously adapted sources retain their own rules.
const pendingPresentation = [...clientSources.keys()].filter(path => byPath.get(path).status === 'queued');
const typedBrowser = new Map(client.map(r => [r.path,r.target]));
// Some pure native services also have an existing browser caller (e.g. a
// read-only patch view). Keep the verified browser graph available to it.
const runtimeOnlyAdapters = new Set([...adapters.values()].filter(row=>!row.retainBrowserValue).map(row=>row.path));
const linked = clientValues(browserCandidates,[...pendingPresentation,...sharedValues],typedBrowser,typePackages,clientPaths,
  [...hostPaths.keys()].filter(p=>browserCandidates.has(p)),runtimeOnlyAdapters,client,libraries);
const inferenceSources = linked.inferenceSources.map(({path,dependencies}) => {
  const source = 'upstream/client/' + path;
  output.set(source,browserCandidates.get(path));
  return {path,gitBlob:byPath.get(path).blob,source,dependencies};
});
for (const type of linked.supportingTypes) {
  const source = 'upstream/client/' + type.path;
  output.set(source,browserCandidates.get(type.path));
  output.set(type.target,type.declaration);
  browserTypes.push({path:type.path,source,target:type.target,gitBlob:byPath.get(type.path).blob,typeLinks:type.typeLinks,
    ...(type.inferredDeclaration && {inferredDeclaration:true})});
}
for (const value of linked.values) {
  const {path, target, links, whole} = value, row = byPath.get(path);
  const source = 'upstream/client/' + path;
  output.set(source,browserCandidates.get(path));
  output.set(target,value.js);
  const entry = {path,gitBlob:row.blob,source,target,links,whole};
  const browserTargets = [target];
  if (whole) {
    entry.declarationTarget = target.replace(/\.js$/,'.d.ts');
    entry.typeLinks = value.typeLinks;
    if (value.inferredDeclaration) entry.inferredDeclaration = true;
    output.set(entry.declarationTarget,value.declaration);
    browserTargets.push(entry.declarationTarget);
  }
  if (clientSources.has(path)) {
    row.targets = browserTargets;
    row.status = whole ? 'client-typed-emitted' : 'client-values-emitted';
  } else row.browserTargets = browserTargets;
  row.ruleIds.push('browser-value-graph');
  browserValues.push(entry);
}
const retainedForScalars=new Map(client.map(row=>[row.path,row.target]));
const resolveScalar=uiScalarLinks(typeSources,retainedForScalars,resolveViewPath);
const localeImplementations=browserValues.filter(r=>!r.whole && r.path.endsWith('/locales.ts')).map(({path,target})=>({path,target}));
const browserLocale=adapted.find(r=>r.path==='packages/client/ui-sidebar-browser/src/client/locales.ts');
localeImplementations.push({path:browserLocale.path,target:browserLocale.browserModule.target});
const resolveLocaleImport=clientResolver(browserCandidates,typePackages,clientPaths);
const localePackages=Object.fromEntries(localePackageImports.map(spec=>[spec,resolveLocaleImport(spec,localeOwner)]));
const locales=localeNamespaces(typeSources,output,localeImplementations,localePackages);
for(const [target,code] of locales.generated) {
  if(output.has(target)) throw Error('Duplicate generated locale type '+target);
  output.set(target,code);
}
for(const {path,declaration} of locales.modules) {
  const value=browserValues.find(r=>r.path===path);
  if(!value) continue;
  const row=byPath.get(path);
  Object.assign(value,{whole:true,declarationTarget:declaration,localeDeclaration:true});
  if(clientSources.has(path)) { row.status='client-typed-emitted'; row.targets.push(declaration); }
  else row.browserTargets.push(declaration);
  row.ruleIds.push('locale-namespaces');
}
for(const {path,target} of [
  ...locales.owners,...locales.projected,{path:slotOwner,target:locales.baseTarget},{path:localeOwner,target:locales.runtimeTarget},
  {path:'packages/client/ui-primitives/src/client/settings-form/SettingsForm.tsx',target:locales.labelsTarget}
]) {
  const row=byPath.get(path);
  if(![...(row.targets??[]),...(row.browserTypeTargets??[])].includes(target)) row.browserTypeTargets=[...(row.browserTypeTargets??[]),target];
  if(!row.ruleIds.includes('locale-namespaces')) row.ruleIds.push('locale-namespaces');
}
const viewLocaleTypes=new Map(browserValues.filter(r=>r.localeDeclaration).map(r=>[r.path,r.declarationTarget]));
const clientInjectionInputs = new Map(desktopInjectionSources.map(path => [path, typeSources.get(path) ?? git(['show', baseline.revision + ':' + path])]));
for (const [target, code] of desktopInjectionClientFiles(clientInjectionInputs)) output.set(target, code);
const pageTypes=browserPageTypes(typeSources,output);
for (const {path,target,typeLinks} of pageTypes.rows) {
  const row=byPath.get(path);
  if (path===pageTypes.frame) {
    const value=browserValues.find(v=>v.path===path);
    if (!value || !output.has(value.target)) throw Error('Missing browser frame implementation');
    Object.assign(value,{whole:true,declarationTarget:target,typeLinks});
    row.status='client-typed-emitted';
  }
  if (!row.targets?.includes(target)) row.targets=[...(row.targets ?? []),target];
  if (!row.ruleIds.includes('browser-page-types')) row.ruleIds.push('browser-page-types');
}
byPath.get(pageTypes.renderer).browserTypeTargets=[pageTypes.observable];
const pageTypeInputs=pageTypes.inputs.map(path=>{
  const existing=[...adapted,...browserValues,...browserTypes,...client].find(row=>row.path===path && row.source);
  const source=existing?.source ?? 'upstream/browser-types/'+path;
  if (!existing) output.set(source,typeSources.get(path));
  return {path,source,gitBlob:byPath.get(path).blob};
});
const pageTypeGraph={inputs:pageTypeInputs,requires:pageTypes.requires,targets:[pageTypes.observable,...pageTypes.rows.map(r=>r.target)]};
const pinnedTestHelpers=new Map();
for(const suite of adapted.filter(row=>row.testImports || row.referenceInputs)) {
  const referenceInputs=(suite.referenceInputs??[]).map(path=>'upstream/adapters/'+path);
  for(const target of [...Object.values(suite.testImports??{}),...referenceInputs]) {
    if(!target.startsWith('upstream/adapters/') || pinnedTestHelpers.has(target)) continue;
    const path=target.slice('upstream/adapters/'.length);
    if(!byPath.has(path)) throw Error('Missing pinned test helper '+path);
    const bytes=git(['show',baseline.revision+':'+path]);
    output.set(target,bytes);
    pinnedTestHelpers.set(target,{path,source:target,gitBlob:byPath.get(path).blob});
  }
}
output.set('tools/ui-test/markdown-corpus.js',markdownCorpus(output.get('upstream/adapters/'+corpusPath)));
const localeInputs=locales.inputs.map(path=>{
  const prior=[...pageTypeInputs,...adapted,...browserValues,...browserTypes,...client].find(r=>r.path===path && r.source);
  const source=prior?.source??'upstream/locale-types/'+path;
  if(!prior) output.set(source,typeSources.get(path));
  return {path,source,gitBlob:byPath.get(path).blob};
});
const localeGraph={inputs:localeInputs,packages:localePackages,requires:locales.requires,implementations:localeImplementations,targets:[...locales.generated.keys()],
  owners:locales.owners,pending:locales.pending};
for (const [roots,prefix,ext] of [[sharedTyped,'app/src/ported/',false],[sharedValues,'app/src/client-modules/',true]]) {
  for (const path of roots) if (!output.has(prefix+(ext ? path.replace(/\.ts$/,'.js') : path)))
    throw Error('Missing browser face of shared host dependency: '+path);
}
for (const row of originals.values()) {
  if (!output.has(row.target)) throw new Error('baseline regression: ' + row.path);
}
for (const row of records) {
  if (row.contractTarget && row.targets && !row.targets.includes(row.contractTarget)) row.targets = [...row.targets, row.contractTarget];
}

// Any native implementation may export data contracts alongside its functions.
// A partial declaration never changes a module's implementation status.

const wireLayouts = new Map();
for (const [path,wire] of wireCatalog(nativePaths, typeSources, typePackages, branded, nativePaths, nativeDomains)) {
  if (wire.fields) wireLayouts.set(path,wire.fields);
  const row = byPath.get(path), mod = wireModuleId(path), target = 'runtime/src/wire_records/' + mod + '.rs';
  const source = 'upstream/contracts/' + mod + '.ts';
  output.set(target,wire.code); output.set(source,typeSources.get(path));
  recordsOnWire.push({path,gitBlob:row.blob,module:mod,target,source,types:wire.types,whole:wire.whole,
    ...(wire.events && { events:wire.events }),
    ...(wire.indices?.size && { sessionEventFields:[...wire.indices].map(([key,type])=>({keys:JSON.parse(key),type})) }),
    ...(wire.forwarding && { forwarding:wire.forwarding })});
  row.wireRecordTarget = target;
  if (!row.ruleIds.includes('wire-record')) row.ruleIds.push('wire-record');
  if (wire.events?.length || wire.indices?.size) row.ruleIds.push('session-event-payload');
  if (wire.forwarding) {
    row.ruleIds.push('named-type-forwarding');
    row.targets=[...new Set([...(row.targets ?? []),target])];
  }
  if (wire.whole && ['no-public-runtime-value','requires-rule','queued'].includes(row.status)) {
    row.status = 'rust-wire-emitted'; row.targets = [target];
  }
}
const errorModules = [];
const buildInputs=readSources(tracked.filter(row=>isLinkedBuildInput(row.path)));
const errors=errorCatalog([...nativePaths],typeSources,typePackages,nativeContracts,sessionErrorSites,{tracked:byPath,paths:clientPaths,buildInputs});
output.set('runtime/src/error_classes/session_sites.rs','use super::{NativeError,NativeCause,WireText,join_text};\n'+errors.sites.join('\n')+'\n');
for (const entry of errors.modules) {
  const row = byPath.get(entry.path);
  const source = adapters.has(row.path) ? 'upstream/adapters/'+row.path : 'upstream/error-classes/'+row.path;
  const target = 'runtime/src/error_classes/'+entry.module+'.rs';
  output.set(source,typeSources.get(entry.path));
  output.set(target,entry.code);
  errorModules.push({path:entry.path,source,target,module:entry.module,gitBlob:row.blob,classes:entry.classes,tuples:entry.tuples,whole:entry.whole});
  row.targets = [...new Set([...(row.targets ?? []),target])];
  if(!row.ruleIds.includes('error-classes')) row.ruleIds.push('error-classes');
  row.errorConstructors = entry.classes.map(c=>c.name);
  if (entry.whole && ['adapted-scope','requires-rule','queued'].includes(row.status)) row.status = 'rust-errors-emitted';
}
output.set('runtime/src/error_classes/catalog.rs',errorModules.map(e=>'pub mod '+e.module+';').join('\n')+'\n');
output.set('runtime/src/error_classes/dispatch.rs',errorDispatch(errorModules));
const configTarget = 'runtime/src/plugin_config_catalog.rs';
const configs = configCatalog(wireEligibleRecords.map(r=>r.path),typeSources,typePackages), pluginConfigs = [];
for (const [path,declarations] of configs) {
  const row = byPath.get(path), raw = typeSources.get(path);
  const source = adapters.has(row.path) ? 'upstream/adapters/'+row.path : 'upstream/config/'+row.path;
  output.set(source,raw);
  pluginConfigs.push({path:row.path,gitBlob:row.blob,source,target:configTarget,
    declarations:declarations.map(({owner,binding,constants,refs,helper})=>({owner,binding,constants,refs,helper}))});
  row.configDeclarations = declarations.map(d=>d.owner);
  row.ruleIds.push('plugin-config');
  row.targets = [...new Set([...(row.targets ?? []),configTarget])];
}
const configRuntime = records.find(r => r.path === 'vendor/schemastery/src/index.ts');
if (configRuntime?.blob !== '6edc132c49e2d0a2d845ddd00a8dae7d2d525380') throw Error('Review the native configuration resolver against the new Schemastery revision');
for (const [path, owner] of [
  ['packages/api/workspace-controller/src/index.ts','WorkspaceController.Config'],
  ['packages/attachment/attachment-local/src/index.ts','LocalAttachmentStore.Config'],
  ['packages/session/session-persistence-jsonl/src/index.ts','Config'],
  ['packages/session/session-persistence-sqlite/src/index.ts','Config'],
  ['packages/storage/storage-json/src/index.ts','Config'],
  ['packages/storage/storage-sqlite/src/index.ts','Config'],
  ['packages/storage/storage-domain/src/index.ts','Config'],
]) {
  if (!configs.get(path)?.some(s=>s.owner===owner)) throw Error('Missing runtime configuration validator '+path+'::'+owner);
}
output.set(configTarget,nativeConfigCatalog(configs));
const syncedSources = configCatalog([...hostPaths.keys()].filter(p=>typeSources.has(p)),typeSources,typePackages,true);
for(const [path,linked] of linkedSettingConfigs([...hostPaths.keys()],typeSources)){
  const existing=syncedSources.get(path)??[];
  const additional=linked.filter(entry=>!existing.some(old=>old.owner===entry.owner));
  if(additional.length)syncedSources.set(path,[...existing,...additional]);
}
syncedSources.set(documentHostSource,[documentConfig(typeSources)]);
syncedSources.set(connectionHostSource,[connectionConfig(typeSources,syncedSources)]);
const generatedRemotes = await remoteContributions(root,pinnedBlobs(tracked.filter(workspaceInput)),upstreamLock);
for(const [path,bytes] of generatedRemotes.out) output.set(path,bytes);
const remoteGraph = {
  assembly:assemblyPath, target:assemblyTarget, office:generatedRemotes.office,
  owners:generatedRemotes.emitted.map(owner=>{
    const reference='upstream/remote-contributions/'+owner.name.split('/')[1];
    output.set(reference+'.js',owner.js);
    output.set(reference+'.d.ts',owner.dts);
    return {name:owner.name,root:owner.root,target:ownerTarget(owner.name),reference,
      jsHash:createHash('sha256').update(owner.js).digest('hex'),
      typeHash:createHash('sha256').update(owner.dts).digest('hex'),
      methods:owner.methods.map(method=>({...method,gitBlob:byPath.get(method.location.file).blob}))};
  }),
};
const gatewayEntries = new Map([...adapters.values()].filter(r=>r.browserModule?.target.startsWith('app/src/gateway/')).map(r=>[r.path,r.browserModule.target]));
gatewayEntries.set(assemblyPath,assemblyTarget);
for(const path of ['vendor/cordis/src/index.ts','packages/client/connection/src/client/index.ts'])
  gatewayEntries.set(path,adapters.get(path).browserModule.target);
const virtualTypes=new Map(),optionalGatewayEntries=new Map();
const startupRemoteNames=new Set(remoteImports(typeSources.get(assemblyPath)));
for(const owner of remoteGraph.owners) {
  const path=generatedTypePath(owner);
  virtualTypes.set(path,output.get(owner.reference+'.d.ts'));
  (startupRemoteNames.has(owner.name)?gatewayEntries:optionalGatewayEntries).set(path,owner.target);
}
const typeInput={get:path=>virtualTypes.get(path) ?? typeSources.get(path) ?? gatewayVendorTypes.get(path)};
const manifests=new Map([...resourceInputs].filter(([path])=>path.endsWith('/package.json')).map(([path,{raw}])=>[path,raw]));
const configPath='tsconfig.base.json', configSource='upstream/gateway-declarations/'+configPath;
const workspaceConfig=git(['show',baseline.revision+':'+configPath]);
const gatewayConfig=gatewayTypeConfig(workspaceConfig,remoteGraph.owners,manifests);
let gatewayTypes=gatewayDeclarations(typeInput,gatewayEntries,gatewayConfig);
const deferredRemoteTypes=[];
function addOptionalGateways(entries) {
  if(!entries.length)return;
  const proposed=new Map([...gatewayEntries,...entries]);
  try {
    const checked=gatewayDeclarations(typeInput,proposed,gatewayConfig);
    gatewayTypes=checked;
    for(const [path,target] of entries)gatewayEntries.set(path,target);
  } catch(error) {
    if(!/^(?:Unreviewed Gateway declaration dependency|Unmapped emitted Gateway type|Gateway declaration )/.test(error.message))throw error;
    if(entries.length===1){deferredRemoteTypes.push({path:entries[0][0],diagnostic:error.message});return;}
    const middle=Math.ceil(entries.length/2);
    addOptionalGateways(entries.slice(0,middle));
    addOptionalGateways(entries.slice(middle));
  }
}
addOptionalGateways([...optionalGatewayEntries]);
for (const [path,data] of gatewayTypes.output) output.set(path,data);
output.set(configSource,workspaceConfig);
const declarationOwners = new Map([...adapted,...client,...browserValues,...browserTypes].filter(row=>row.source).map(row=>[row.path,row]));
const usedManifests=new Set([...gatewayTypes.used].map(key=>gatewayConfig.provenance.get(key)).filter(Boolean));
const gatewayTypeGraph = {
  entries:[...gatewayEntries], deferredRemoteTypes, targets:[...gatewayTypes.output.keys()],
  tsconfig:{path:configPath,source:configSource,gitBlob:byPath.get(configPath).blob},
  manifests:[...usedManifests].sort().map(path=>{
    const source='upstream/gateway-declarations/'+path;
    output.set(source,manifests.get(path));
    return {path,source,gitBlob:byPath.get(path).blob};
  }),
  inputs:gatewayTypes.inputs.filter(path=>!virtualTypes.has(path)).map(path=>{
    const source = declarationOwners.get(path)?.source ?? 'upstream/gateway-declarations/'+path;
    if (!output.has(source)) output.set(source,typeInput.get(path));
    return {path,source,gitBlob:byPath.get(path).blob};
  }),
};
const compiledStyles=browserStyleOwners({classTypes:stylesheetTypesByAsset(cssTypes.owners),sources:browserCandidates,styles:new Map(styles.map(r=>[r.path,styleFiles.get(r.path)])),
  packages:resourceInputs,preset:typeSources.get(clientBuildPreset)});
const compiledStylePath=(spec,path)=>spec.startsWith('.')&&compiledStyles.has(posix.join(posix.dirname(path),spec))
  ?posix.join(posix.dirname(path),spec):undefined;
const runtimeOwners=new Map([...adapted.filter(r=>r.browserModule).map(r=>[r.path,r.browserModule.target]),
  ...client.map(r=>[r.path,r.target]),...browserValues.map(r=>[r.path,r.target]),...[...compiledStyles].map(([p,r])=>[p,r.target])]);
for(const owner of remoteGraph.owners)runtimeOwners.set(generatedTypePath(owner),owner.target);
const retainedValueOwners=retainedBrowserValues(adapted,r=>typeSources.get(r.path),
  target=>output.get(target)??readFileSync(resolve(root,target)),libraries).filter(r=>!runtimeOwners.has(r.path));
for(const r of retainedValueOwners){
  runtimeOwners.set(r.path,r.target);
  if(!output.has(r.target))output.set(r.target,readFileSync(resolve(root,r.target)));
}
const browserRuntimeRoots=pendingPresentation.filter(path=>byPath.get(path).status==='queued'&&!runtimeOwners.has(path));
const resolvePublicType=gatewayResolver(typeInput,gatewayConfig.paths,gatewayConfig.exports);
const resolveBrowserValue=(spec,path)=>compiledStylePath(spec,path)??resolveUiPath(spec,path)??resolvePublicType(spec,path);
const compositionSources=new Map([...typeSources,...gatewayVendorTypes]);
const surfaceAnchors=new Map([...gatewayTypes.surfaces,...browserTypes.map(r=>[r.path,r.target]),
  ...browserValues.filter(r=>r.whole).map(r=>[r.path,r.declarationTarget]),...client.map(r=>[r.path,r.target])]);
const slotTypes=slotPublicTypes(typeInput,resolvePublicType,surfaceAnchors).map(({path,target,dependencies,links,declaration})=>{
  const value=browserValues.find(r=>r.path===path),adapter=adapted.find(r=>r.path===path);
  const source=(value??adapter)?.source,js=target.replace(/\.d\.ts$/,'.js');
  if (!source||!output.has(js)||output.has(target)) throw Error('Missing slot implementation or conflicting slot declaration: '+path);
  output.set(target,declaration);
  if (path===slotRendererPath) {
    if (!value||value.target!==js) throw Error('Missing renderer exports');
    Object.assign(value,{whole:true,declarationTarget:target,slotDeclaration:true});
    byPath.get(path).status='client-typed-emitted';
  }
  const row=byPath.get(path);
  row.targets=[...new Set([...(row.targets??[]),target])];
  row.ruleIds.push('svelte-slot-public-types');
  runtimeOwners.set(path,js);
  surfaceAnchors.set(path,target);
  return {path,target,js,source,gitBlob:row.blob,dependencies,links};
});
const projectedSlotTypes=new Map(slotTypes.map(({path,target})=>[path,{target,declaration:output.get(target)}]));
const pendingViews=new Map([...presentationSources].filter(([path])=>byPath.get(path).status==='requires-adapter'));
const tooltipTarget='app/src/primitives/Tooltip.svelte';
const slotOutlets={ordinary:'app/src/ForwardSlot.svelte',factory:'app/src/FactoryOutlet.svelte'};
const supplementalViews=new Map();
const viewGraphOptions={renderParts:true,sources:typeSources,packages:typePackages,localeTypes:viewLocaleTypes,projectedSlotTypes,output,owners:adapted,knownViews,
  passiveComponents:new Set(iconModules.flatMap(row=>row.components.map(c=>c.target))),
  completeModules:new Map(iconModules.map(r=>[r.path,r.index])),retainedTypes:new Map(client.map(r=>[r.path,r.target])),
  resolvePath:resolveViewPath,slotOutlets,staticComponents:new Map([tooltipTarget,...Object.values(slotOutlets)].map(p=>[p,readFileSync(resolve(root,p))])),
  optionsFor:path=>({styles:retainedStyles,resolveScalar,reactNodeTypes:presentationTypeTarget,clsxVersion:libraries.pin('clsx',path)?.version})};
const projectedViews=projectViewGraph(pendingViews,{...viewGraphOptions,supplementalViews});
for (const [path,raw] of presentationSources) {
  const row=byPath.get(path);
  if (row.status!=='requires-adapter') continue;
  const classLibrary=libraries.pin('clsx',path);
  const {output:files,components,values,whole,erasedImports,diagnostics,importsClsx,renderParts}=projectedViews.get(path);
  if (!files.size) continue;
  for (const [target,code] of files) {
    if (output.has(target)) throw Error('Conflicting generated UI target: '+target);
    if (target.endsWith('.svelte')) compile(code,{filename:target,generate:'client'});
    output.set(target,code);
  }
  const source='upstream/tsx-projections/'+path;
  output.set(source,raw);
  const targets=[...files.keys()];
  uiProjections.push({path,gitBlob:row.blob,source,targets,components,values,whole,erasedImports,diagnostics,
    ...(renderParts?.length&&{renderParts}),
    ...(importsClsx && {classLibrary})});
  row.targets=[...(row.targets ?? []),...targets];
  row.ruleIds.push('tsx-projection');
  if (whole) {row.status='svelte-emitted'; delete row.diagnostic;}
}
const supplementalUi=[];
for(const [path,result] of supplementalViews){
  const prior=adapted.find(r=>r.path===path), original=byPath.get(path);
  if(!prior?.source||!result.whole)throw Error('Incomplete supplemental UI owner: '+path);
  for(const [target,code] of result.output){
    if(output.has(target))throw Error('Conflicting supplemental UI target: '+target);
    if(target.endsWith('.svelte'))compile(code,{filename:target,generate:'client'});
    output.set(target,code);
  }
  const targets=[...result.output.keys()];
  original.targets=[...new Set([...original.targets,...targets])];
  supplementalUi.push({path,gitBlob:original.blob,source:prior.source,targets,components:result.components});
}
const mountedConsumers=new Map([...output].filter(([p])=>p.endsWith('.svelte')));
for(const path of primaryViewConsumers)if(!mountedConsumers.has(path))mountedConsumers.set(path,readFileSync(resolve(root,path)));
const mountedRequests=requestedViewMounts(mountedConsumers);
// The additional TSX inputs may already own a different public implementation.
// Publish only components requested by a real product consumer from these inputs.
const additionalViewInputs=new Map([...typeSources].filter(([path])=>
  path.endsWith('.tsx')&&byPath.get(path)?.track==='ui'&&!pendingViews.has(path)));
const additionalViewGraph=projectViewGraph(additionalViewInputs,viewGraphOptions);
const mountedViews=materializeViewMounts(mountedRequests,new Map([...projectedViews,...additionalViewGraph]),
  {sources:typeSources,records:byPath,output});
for(const view of mountedViews){
  const row=byPath.get(view.path);
  row.targets=[...new Set([...(row.targets??[]),...view.targets])];
}
const projectedControlBarrel=projectedBarrelExports({path:controlIndex,target:controlIndexTarget,original:typeSources.get(controlIndex),
  current:output.get(controlIndexTarget),rows:uiProjections,resolvePath:(path,spec)=>spec.startsWith('.')?resolveViewPath(path,spec):undefined,output});
output.set(controlIndexTarget,projectedControlBarrel.code);
const projectionSuite='tools/ui-test/generated-projection-cases.mjs';
const testImport=path=>JSON.stringify(posix.relative(posix.dirname(projectionSuite),path));
const suiteImports=[], suiteCases=[];
for (const entry of [...uiProjections.filter(row=>row.whole),...supplementalUi]) {
  const facade=entry.targets.find(target=>target.endsWith('/index.js'));
  if (!facade) throw Error('Missing complete Svelte module: '+entry.path);
  const index=suiteCases.length;
  suiteImports.push('import * as original'+index+' from '+testImport(entry.source)+';',
    'import * as converted'+index+' from '+testImport(facade)+';');
  const names=entry.components.filter(c=>c.public).map(c=>c.name);
  suiteCases.push('{ path:'+JSON.stringify(entry.path)+', names:'+JSON.stringify(names)
    +', props:'+projectionInputCases(entry.path,typeSources.get(entry.path),names,(projectedViews.get(entry.path)??supplementalViews.get(entry.path)).fixtureTypes)
    +', original:original'+index+', converted:converted'+index+' }');
}
output.set(projectionSuite,[...suiteImports,'export const projectionCases=['+suiteCases.join(',\n')+'];',''].join('\n'));
for(const view of uiProjections.filter(r=>r.whole)){
  const entry=view.targets.find(p=>p.endsWith('/index.d.ts'));
  if(!entry||!output.has(entry)||!output.has(entry.replace(/\.d\.ts$/,'.js')))throw Error('Missing published Svelte entry: '+view.path);
  surfaceAnchors.set(view.path,entry);
}
const projectionInputs={sources:compositionSources,adapted,generated:output,owners:runtimeOwners,resolve:resolveBrowserValue,
  tracked:byPath,packages:typePackages,paths:clientPaths};
const partialProjectionOwners=browserProjectionOwners(projectionInputs);
const existingForwards=existingProjectionForwards(projectionInputs);
const browserFacadeCandidates=projectionFacadeCandidates({...projectionInputs,forwards:existingForwards});
const nativeOnlyBrowser=nativeOnlyBrowserSources(adapted);
const resolveShared=runtimeResolution(compositionSources,resolveBrowserValue,projectionInputs);
const resolveForBrowser=(spec,path)=>{
  const candidate=resolveBrowserValue(spec,path);
  return nativeOnlyBrowser.has(candidate)?resolveShared(spec,path):candidate;
};
const controlTypeModules=[];
for(const [path,target] of controlSources){
  const actual=output.get(target);
  if(actual===undefined)continue;
  const control=controlTypeModule(path,typeSources.get(path),target,actual,publicControls.owners);
  if(!control)continue;
  const {files,...metadata}=control;
  for(const [file,bytes] of files)output.set(file,bytes);
  surfaceAnchors.set(path,control.declarationTarget);
  const row=byPath.get(path);
  row.targets=[...new Set([...(row.targets??[]),...files.keys()])];
  row.ruleIds.push('svelte-public-control');
  controlTypeModules.push(metadata);
}
const {declaration:presentationDts,...presentationTypeLock}=presentationTypes(root,upstreamLock,browserPackages);
output.set(presentationTypeLock.target,presentationDts);
const checkedTypeFiles=new Map();
const browserGenerated=new Map(output),browserSourceInputs=[];
for(const r of compiledStyles.values()) {
  browserGenerated.set(r.target,r.js);browserGenerated.set(r.declarationTarget,r.declaration);
  surfaceAnchors.set(r.path,r.declarationTarget);
}
for(const binding of adapters.values()) for(const file of binding.browserSourceInputs??[]) {
  if (!binding.targets.includes(file) || !file.startsWith('app/src/') || !file.endsWith('.js') ||
      posix.normalize(file)!==file || browserGenerated.has(file)) throw Error('Invalid authored browser adapter input: '+file);
  const bytes=readFileSync(resolve(root,file));
  browserGenerated.set(file,bytes);
  browserSourceInputs.push({path:file,owner:binding.path,hash:createHash('sha256').update(bytes).digest('hex')});
}
const browserLinks=await browserRuntimeLinks({root,sources:browserCandidates,roots:browserRuntimeRoots,owners:runtimeOwners,
  generated:browserGenerated,resolve:resolveForBrowser,libraries,stylePaths:new Set(compiledStyles.keys()),publicTypes:{anchors:surfaceAnchors,resolve:(spec,path)=>compiledStylePath(spec,path)??resolvePublicType(spec,path)},projections:partialProjectionOwners,
  blocked:new Set([...runtimeOnlyAdapters].filter(path=>!browserFacadeCandidates.has(path)&&!nativeOnlyBrowser.has(path)))});
const browserStyles=[],compiledStyleTargets=new Map();
for(const path of new Set(browserLinks.values.flatMap(r=>r.bindings.map(b=>b.path)).filter(p=>compiledStyles.has(p)))) {
  const r=compiledStyles.get(path);
  output.set(r.target,r.js);output.set(r.declarationTarget,r.declaration);output.set(r.metadataTarget,r.metadata);
  compiledStyleTargets.set(r.target,r);
  browserStyles.push({path,target:r.target,declarationTarget:r.declarationTarget,metadataTarget:r.metadataTarget,package:r.package,key:r.key,
    compiledHash:createHash('sha256').update(r.css).digest('hex')});
}
const provisionalValues=new Map(),unusedValueOutputs=new Map();
for (const {path,target,links,dependencies,external,bindings,js,runtime,checkedOriginal,publishedCheck} of browserLinks.values) {
  const row=byPath.get(path),source='upstream/client/'+path;
  provisionalValues.set(path,{status:row.status,targets:row.targets,browserTargets:row.browserTargets,hadSource:output.has(source)});
  output.set(source,browserCandidates.get(path)); output.set(target,js);
  if (publishedCheck) for (const [file,hash] of publishedCheck.files) checkedTypeFiles.set(file,hash);
  browserValues.push({path,gitBlob:row.blob,source,target,links,whole:false,
    runtimeLinks:{runtime,bindings,dependencies:[...dependencies],external,...(checkedOriginal&&{checkedOriginal}),
      ...(publishedCheck&&{publishedImports:publishedCheck.imports})}});
  row.ruleIds.push('linked-browser-implementation');
  if (clientSources.has(path) && row.status==='queued') { row.status='client-values-emitted'; row.targets=[target]; }
  else row.browserTargets=[...new Set([...(row.browserTargets??[]),target])];
}
const projectionFacades=[...browserProjectionFacades({candidates:browserFacadeCandidates,values:browserLinks.values})].map(([path,facade])=>{
  const {target,ownerTarget,names,js}=facade;
  output.set(target,js);
  return {path,target,ownerTarget,names:[...names]};
});
if (browserLinks.values.some(r=>browserFacadeCandidates.has(r.path) && !projectionFacades.some(f=>f.path===r.path)))
  throw Error('A linked browser source did not replace its old projection');
const existingBrowserForwards=[...existingForwards.values()].map(({js,...entry})=>{
  output.set(entry.target,js);
  return entry;
});
await checkPublishedBrowserTargets(root,output,[...projectionFacades,...existingBrowserForwards].map(f=>f.target));
const usedProjections=new Set(browserLinks.values.flatMap(r=>r.bindings.filter(b=>b.names).map(b=>b.path)));
const proofPaths=new Set([...usedProjections].flatMap(path=>[path,...(partialProjectionOwners.get(path).dependencies??[])]));
for(const r of browserLinks.values)if(nativeOnlyBrowser.has(r.path))proofPaths.add(r.path);
for (const path of [...proofPaths]) {
  const parts=path.split('/src/'),manifest=parts[0]+'/package.json';
  if (parts.length>1 && resourceInputs.has(manifest)) proofPaths.add(manifest);
}
const projectionProofInputs=[...proofPaths].map(path=>{
  const source='upstream/browser-projections/'+path;
  output.set(source,compositionSources.get(path)??resourceInputs.get(path).raw);
  return {path,source,gitBlob:byPath.get(path).blob};
});
const browserOriginalChecks=browserLinks.originalChecks.map(({path,dependencies})=>{
  const source='upstream/client-checks/'+path;
  output.set(source,browserCandidates.get(path));
  return {path,source,dependencies,gitBlob:byPath.get(path).blob};
});
for (const [path,cause] of browserLinks.failures) if (byPath.get(path)?.status==='queued') byPath.get(path).browserValueDiagnostic=cause;
finishPhase('browserConversionAndLinks');
const sourceProjects=originalProjectDeclarations({root,repo,revision:baseline.revision,remotes:generatedRemotes.emitted});
const hostSolution=git(['show',baseline.revision+':tsconfig.host.json']);
const hostProjects=originalProjectDeclarations({root,repo,revision:baseline.revision,remotes:generatedRemotes.emitted,side:'host'});
const hostInput=hostProjectInputs(hostProjects,hostSolution);
const hostSolutionRow={path:'tsconfig.host.json',source:'upstream/host-project-declarations/tsconfig.host.json',gitBlob:byPath.get('tsconfig.host.json').blob};
output.set(hostSolutionRow.source,hostSolution);
output.set(hostInput.target,hostInput.bytes);
const hostProjectBuild={...hostInput.record,solution:hostSolutionRow};
finishPhase('originalProjectDeclarations');
const originalProjects=new Map(sourceProjects.declarations.map(row=>[row.path,row]));
for(const path of markdownSources){
  const original=originalProjects.get(path),target=markdownTarget(path);
  if(!original||!output.has(target))continue;
  const lowered=elementReturnDeclarations(original.declaration,target,output.get(target),readFileSync(resolve(root,viewElementHelper)));
  if(lowered)originalProjects.set(path,{...original,sourceDeclaration:original.declaration,declaration:lowered.declaration,renderReturns:lowered.proof});
}
const usedProjectConfigs=new Map();
const projectBuildInputs=['tsconfig.client.json','package.json'].map(path=>{
  const source='upstream/project-declarations/'+path;
  output.set(source,git(['show',baseline.revision+':'+path]));
  return {path,source,gitBlob:byPath.get(path).blob};
});
const directProjects=browserProjects(output.get(projectBuildInputs[0].source)).map(p=>p.endsWith('.json')?p:p+'/tsconfig.json');
const builtProjects=new Set(sourceProjects.projects.map(r=>r.path));
const unbuiltDirectProjects=directProjects.filter(path=>!builtProjects.has(path));
// Only first-pass failures without an existing implementation are eligible.
// Keep this after both runtime linkers and the pinned TypeScript project build.
const helperPaths=browserRuntimeRoots.filter(path=>byPath.get(path)?.status==='queued' &&
  projectHelperCandidate(path,browserLinks.failures.get(path)));
const helperOwners=new Map([...runtimeOwners,...browserLinks.values.map(r=>[r.path,r.target])]);
const helperOutput=new Map([...browserGenerated,...output]);
const helperPackageInputs=new Map([...buildInputs,[clientBuildPreset,typeSources.get(clientBuildPreset)]]);
const helperPackageOwner=projectHelperPackageResolver({tracked:byPath,inputs:helperPackageInputs,sources:compositionSources});
const helpers=await projectCheckedRelativeHelpers({root,paths:helperPaths,sources:browserCandidates,
  projects:originalProjects,successfulProjects:sourceProjects.projects,owners:helperOwners,generated:helperOutput,
  resolve:resolveForBrowser,packageOwner:helperPackageOwner,libraries,blocked:new Set([...runtimeOnlyAdapters,...adapters.keys(),...partialProjectionOwners.keys()])});
const deferredValues=[],projectCheckedHelpers=[],projectCheckedPackageInputs=[];
for(const path of [...new Set(helpers.rows.flatMap(r=>(r.packages??[]).flatMap(p=>p.inputs)))].sort()){
  const source='upstream/project-helper-packages/'+path;
  output.set(source,helperPackageInputs.get(path));
  projectCheckedPackageInputs.push({path,source,gitBlob:byPath.get(path).blob});
}
for(const helper of helpers.rows){
  const {path,target,js,links,dependencies,project,configBlob,gitBlob}=helper;
  const row=byPath.get(path),source='upstream/client/'+path,configSource='upstream/project-declarations/'+project;
  if(output.has(target)||row.blob!==gitBlob||byPath.get(project)?.blob!==configBlob)throw Error('Conflicting checked helper: '+path);
  if(!usedProjectConfigs.has(project)){
    output.set(configSource,git(['show',baseline.revision+':'+project]));
    usedProjectConfigs.set(project,{path:project,source:configSource,gitBlob:configBlob});
  }
  output.set(source,browserCandidates.get(path));output.set(target,js);
  projectCheckedHelpers.push({path,project,configBlob,gitBlob,target,dependencies,...(helper.packages&&{packages:helper.packages}),...(helper.external&&{external:helper.external}),firstFailure:browserLinks.failures.get(path)});
  deferredValues.push({path,gitBlob,source,target,links,whole:false,runtimeLinks:{runtime:true,bindings:[],external:helper.external??[],
    dependencies:dependencies.map(([dep])=>dep),projectChecked:true}});
  row.status='client-values-emitted';row.targets=[...new Set([...(row.targets??[]),target])];
  row.ruleIds.push('linked-browser-implementation');delete row.browserValueDiagnostic;
}
const typeGraphInput=projectTypeInputs(new Map([...compositionSources,...virtualTypes]),originalProjects,surfaceAnchors);
output.set(typeGraphInput.reference.target,typeGraphInput.bytes);
const routeTypes=projectTypeRoutes(root,typeGraphInput.data,gatewayConfig);
const surfaceFailures=new Map();
const deferredMap=new Map(deferredValues.map(r=>[r.path,r]));
const deferredGroups=projectHelperGroups(helpers.rows,path=>browserLinks.failures.get(path)).map(group=>group.map(r=>deferredMap.get(r.path)));
const surfaces=publishedClientSurfaceLinks({root,projectLocaleScopes:projectLocaleScopes(originalProjects,localeGraph.owners),sources:typeInput,values:browserValues,deferredGroups,anchors:surfaceAnchors,originalProjects,routeTypes,failures:surfaceFailures,
  resolve:resolvePublicType,generated:output,libraries});

browserValues.push(...deferredValues);
const valueModules=new Map(browserValues.map(row=>[row.path,row])),componentTypeFragments=[];
for (const [path,failure] of surfaceFailures) byPath.get(path).browserTypeDiagnostic=failure;
for (const linked of surfaces) {
  const {path,target,declaration,typeLinks}=linked, value=linked.implementation && valueModules.get(path);
  if(typeLinks.react && byPath.has(path))byPath.get(path).ruleIds.push('client-presentation-types');
  if (output.has(target) && output.get(target).toString()!==declaration) throw Error('Conflicting browser surface: '+target);
  output.set(target,declaration);
  const row=byPath.get(path);
  const anchored=linked.anchoredProof;
  if (anchored) for (const [file,hash] of anchored.files) checkedTypeFiles.set(file,hash);
  const proof=anchored?{publishedTypeImports:anchored.imports}:{};
  if(linked.pinnedTypeModules)proof.pinnedTypeModules=linked.pinnedTypeModules;
  if(linked.sourceScopeImports)proof.sourceScopeImports=linked.sourceScopeImports;
  if(linked.projectLocales)proof.projectLocales=linked.projectLocales;
  if(linked.namedTypeRoutes)proof.namedTypeRoutes=linked.namedTypeRoutes;
  if(linked.originalProject){
    const {project,configBlob,sourceBlob,renderReturns}=linked.originalProject;
    const original=linked.originalProject.sourceDeclaration??linked.originalProject.declaration;
    if(sourceBlob!==row?.blob || byPath.get(project)?.blob!==configBlob)throw Error('Original compiler source differs: '+path);
    const artifact='upstream/project-declarations/'+path+'.d.ts';
    const source='upstream/project-declarations/'+project;
    output.set(artifact,original);
    if(!usedProjectConfigs.has(project)){
      output.set(source,git(['show',baseline.revision+':'+project]));
      usedProjectConfigs.set(project,{path:project,source,gitBlob:configBlob});
    }
    proof.originalProjectDeclaration={artifact,project,configBlob,sourceBlob,...(renderReturns&&!linked.componentFragment&&{renderReturns}),declarationHash:createHash('sha256').update(original).digest('hex')};
    row.ruleIds.push('client-project-declarations');
  }
  if (value) {
    Object.assign(value,{declarationTarget:target,typeLinks,whole:true,linkedSurface:true,...proof});
    if (linked.declarationOwner) value.declarationOwner=linked.declarationOwner;
    if (row.status==='client-values-emitted') {
      row.status='client-typed-emitted'; row.targets=[...new Set([...(row.targets ?? []),target])];
    }
  } else {
    const source='upstream/client/'+path;
    output.set(source,typeInput.get(path));
    const support={path,source,gitBlob:row.blob,target,typeLinks,linkedSurface:true,...proof};
    if(linked.componentFragment)componentTypeFragments.push({...support,componentFragment:linked.componentFragment});
    else browserTypes.push(support);
  }
  row.ruleIds.push('client-signature-links');
}
const liveBrowserValues=requiredBrowserValues(browserValues.filter(r=>r.runtimeLinks));
for (let i=browserValues.length-1;i>=0;i--) {
  const value=browserValues[i];
  if (!value.runtimeLinks || liveBrowserValues.has(value.path)) continue;
  const row=byPath.get(value.path),prev=provisionalValues.get(value.path);
  row.status=prev.status; row.targets=prev.targets; row.browserTargets=prev.browserTargets;
  row.ruleIds=row.ruleIds.filter(rule=>rule!=='linked-browser-implementation');
  if (!prev.hadSource && !browserTypes.some(r=>r.source===value.source)) output.delete(value.source);
  unusedValueOutputs.set(value.target,output.get(value.target));
  output.delete(value.target); browserValues.splice(i,1);
}
output.set(protocolTarget,compileGatewayProtocol(typeSources.get(protocolPath)));
output.set('runtime/src/profile_editor_contract.rs',profileEditorContract(typeSources));
output.set('runtime/src/settings_form_contract.rs',settingsFormContract(typeSources));
const appearance=desktopThemeSchema(typeSources);
syncedSources.set(themeHostPath,[appearance]);
const themeDocuments=desktopThemeDocuments(typeSources);
output.set('desktop/src/theme_boot.js',themeDocuments.init);
output.set('desktop/src/shell_theme_contract.rs',themeDocuments.rust);
output.set('app/src/native-theme.js',themeDocuments.bridge);
const syncedConfigs = new Map(), syncedConfigRows=[], evidence=new Set();
for (const [path,schemas] of syncedSources) {
  const publishable = schemas.filter(s=>s.owner==='Config' && s.schema.type==='object' &&
    Object.values(s.schema.fields).some(f=>f.volatile));
  if (!publishable.length) continue;
  for (const decl of publishable) evidence.add(decl);
  syncedConfigs.set(path,publishable);
  const row = byPath.get(path);
  row.ruleIds.push('synced-config');
  row.targets = [...new Set([...(row.targets ?? []),'runtime/src/synced_config_catalog.rs'])];
}
for (const decl of evidence) for (const ref of decl.refs) {
  const dependency=syncedSources.get(ref.path)?.find(d=>d.owner===ref.owner);
  if (!dependency) throw Error('Missing synced schema dependency '+ref.path+'::'+ref.owner);
  evidence.add(dependency);
}
for (const [path,schemas] of syncedSources) {
  const needed=schemas.filter(s=>evidence.has(s));
  if (!needed.length) continue;
  const source='upstream/config/'+path;
  output.set(source,typeSources.get(path));
  for(const schema of needed)for(const input of schema.fieldInputs??[]){
    if(byPath.get(input.path)?.blob!==input.gitBlob)throw Error('Linked setting source differs: '+input.path);
    output.set(input.source,typeSources.get(input.path));
  }
  syncedConfigRows.push({path,gitBlob:byPath.get(path).blob,source,
    declarations:needed.map(({owner,binding,refs,constants,themeInputs,themeImports,importedValues,fieldInputs})=>({owner,binding,refs,constants,themeInputs,themeImports,importedValues,fieldInputs,project:syncedConfigs.get(path)?.some(s=>s.owner===owner)??false}))});
}
output.set('runtime/src/synced_config_catalog.rs',nativeConfigCatalog(syncedConfigs,'lookup_synced'));
output.set('runtime/src/session_header_contract.rs',releasedHeaderContract(typeSources));
const headerInputs=headerReferencePaths.map(path=>{
  const prior=[...adapted,...recordsOnWire,...errorModules,...branded,...nativeContracts].find(row=>row.path===path && row.source);
  const source=prior?.source ?? 'upstream/session-headers/'+path;
  if(!prior) output.set(source,typeSources.get(path));
  return {path,source,gitBlob:byPath.get(path).blob};
});
output.set('runtime/src/session_format_json_contract.rs',sessionJsonContract(typeSources.get(sessionJsonPath).toString()));
output.set('runtime/src/terminal_session_output_contract.rs', sessionOutputContract(typeSources.get(sessionOutputPath).toString()));
output.set('runtime/src/fs_patch/contract.rs',patchContract(typeSources));
output.set('runtime/src/patch_tool/contract.rs',patchAdmissionContract(typeSources));
output.set('runtime/src/fs_observation_contract.rs',observationPolicyContract(typeSources));
output.set('runtime/src/read_image/contract.rs',imageToolContract(typeSources));
output.set('runtime/src/read_tool/contract.rs',readToolContract(typeSources));
output.set('runtime/src/terminal_output_contract.rs', terminalOutputContract(typeSources.get(terminalOutputPath).toString()));
finishPhase('publicDeclarationLinks');
const scalarModules = [];
for (const row of wireEligibleRecords) {
  // Integrated adapters can retain a previously generated public UTF-16 function.
  const retained = adapters.get(row.path)?.retainScalarExports ?? [];
  if (!retained.length && !['requires-rule','queued','adapted-scope'].includes(row.status)) continue;
  const path = row.path, raw = typeSources.get(path);
  const lowered = scalarFunctions(path,raw.toString('utf8'));
  for (const name of retained) if (!lowered?.functions.some(f=>f.name === name)) throw Error('Missing native scalar export '+path+'::'+name);
  if (!lowered) continue;
  const module = wireModuleId(path);
  const target = 'runtime/src/scalar_functions/' + module + '.rs';
  const source = row.wireRecordTarget ? 'upstream/contracts/' + module + '.ts' : adapters.has(path)
    ? 'upstream/adapters/' + path : 'upstream/translated/scalar/' + module + '.ts';
  output.set(source,raw);
  output.set(target,lowered.code);
  scalarModules.push({path,gitBlob:row.blob,source,target,module,functions:lowered.functions,constants:lowered.constants,regexConstants:lowered.regexConstants,regexSamples:lowered.regexSamples,exportedConstants:lowered.exportedConstants,whole:lowered.whole});
  row.ruleIds.push('scalar-functions');
  row.scalarFunctionTarget = target;
  row.scalarFunctions = lowered.functions.map(fn=>fn.name);
  row.targets = [...(row.targets ?? []),target];
  if (lowered.whole && ['requires-rule','queued'].includes(row.status)) {
    row.status = 'rust-scalar-emitted';
    delete row.diagnostic;
  }
}
output.set('runtime/src/scalar_functions/mod.rs',scalarModules.map(row => 'pub mod '+row.module+';').join('\n')+'\n');
output.set('runtime/examples/scalar_cases/dispatch.rs',scalarProbeDispatch(scalarModules));
const partialScalars = [];
const existingValues = new Map(dataModules.concat(stringSets).map(entry=>[entry.path, new Set(entry.exports)]));
for (const entry of scalarModules) {
  const names = existingValues.get(entry.path) ?? new Set();
  for (const value of entry.exportedConstants) names.add(value.name);
  for (const fn of entry.functions) if (fn.exported) names.add(fn.name);
  existingValues.set(entry.path,names);
}
const snapshots = new Map([...recordsOnWire,...scalarModules,...dataModules,...errorModules].map(entry=>[entry.path,entry.source]));
for (const row of wireEligibleRecords) {
  const retained = adapters.get(row.path)?.retainScalarDeclarations ?? [];
  if (row.status !== 'requires-rule' && !retained.length) continue;
  const raw = typeSources.get(row.path);
  const part = partialScalarDeclarations(row.path,raw.toString('utf8'),{exclude:existingValues.get(row.path)});
  for (const name of retained) {
    if (!part?.exports.some(declaration => declaration.name === name)) {
      throw Error('Missing native scalar declaration '+row.path+'::'+name);
    }
  }
  if (!part) continue;
  const module = wireModuleId(row.path);
  const target = 'runtime/src/scalar_declarations/'+module+'.rs';
  const source = snapshots.get(row.path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,raw);
  output.set(target,part.code);
  partialScalars.push({path:row.path,gitBlob:row.blob,source,target,module,exports:part.exports});
  row.ruleIds.push('scalar-declarations');
  row.targets = [...(row.targets ?? []),target];
}
output.set('runtime/src/scalar_declarations/mod.rs',partialScalars.map(row=>'pub mod '+row.module+';').join('\n')+'\n');
output.set('runtime/examples/declaration_values.rs',declarationValueProbe(partialScalars));
const scalarOrigins = new Map();
for (const [registry,owners] of [['scalar_functions',scalarModules],['scalar_declarations',partialScalars]]) {
  for (const owner of owners) {
    const names = scalarOrigins.get(owner.path) ?? new Map();
    for (const value of owner.exportedConstants ?? owner.exports) {
      names.set(value.name,{type:value.type, rust:'crate::'+registry+'::'+owner.module+'::C_'+value.name});
    }
    scalarOrigins.set(owner.path,names);
  }
}
const forwardedScalars = [];
const nativeInputs = new Map(wireEligibleRecords.map(row=>[row.path,typeSources.get(row.path)]));
for (const [path,exports] of scalarExports(nativeInputs,scalarOrigins,byPath)) {
  const row = byPath.get(path), module = wireModuleId(path);
  const source = snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  const target = 'runtime/src/scalar_exports/'+module+'.rs';
  output.set(source,typeSources.get(path));
  output.set(target,'#![allow(non_upper_case_globals)]\n'+exports.map(e=>'pub use '+e.rust+' as C_'+e.name+';').join('\n')+'\n');
  forwardedScalars.push({path,gitBlob:row.blob,source,target,module,exports});
  row.ruleIds.push('scalar-forwarding');
  row.targets = [...(row.targets ?? []),target];
}
output.set('runtime/src/scalar_exports/mod.rs',forwardedScalars.map(row=>'pub mod '+row.module+';').join('\n')+'\n');
const facadeCandidates=new Set(wireEligibleRecords.filter(row=>
  ['requires-rule','queued','no-public-runtime-value'].includes(row.status)
  || ['rust-emitted','rust-data-emitted'].includes(row.status) && !row.completePublicSurface).map(row=>row.path));
const moduleFacades=[];
for (const [path,facade] of nativeModuleFacades(typeSources,{rust,nativeContracts,recordsOnWire,branded,scalarModules,partialScalars},
  {packages:typePackages,tracked:byPath,eligible:nativePaths,candidates:facadeCandidates})) {
  const row=byPath.get(path), module=wireModuleId(path), target='runtime/src/module_facades/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(path));
  output.set(target,facade.code);
  moduleFacades.push({path,gitBlob:row.blob,module,target,source,exports:facade.exports,
    declarations:facade.declarations,dependencies:facade.dependencies});
  row.targets=[...new Set([...(row.targets ?? []),target])];
  row.ruleIds.push('rust-module-facade');
  row.status='rust-facade-emitted';
  delete row.diagnostic;
}
output.set('runtime/src/module_facades/mod.rs',moduleFacades.map(row=>'pub mod '+row.module+';').join('\n')+'\n');
const initializerModules=[];
for (const row of wireEligibleRecords) {
  const retained = adapters.get(row.path)?.retainLiteralInitializers ?? [];
  if (row.status !== 'requires-rule' && !retained.length) continue;
  const translated=dataInitializers(row.path,typeSources.get(row.path).toString('utf8'));
  for (const name of retained) {
    if (!translated?.items.some(item => item.name === name)) {
      throw Error('Missing native literal initializer '+row.path+'::'+name);
    }
  }
  if (!translated) continue;
  const module=wireModuleId(row.path), target='runtime/src/literal_initializers/'+module+'.rs';
  const source=snapshots.get(row.path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(row.path));
  output.set(target,translated.code);
  initializerModules.push({path:row.path,gitBlob:row.blob,module,source,target,items:translated.items});
  row.ruleIds.push('literal-initializers');
  row.targets=[...(row.targets ?? []),target];
}
output.set('runtime/src/literal_initializers/mod.rs',initializerModules.map(row=>'pub mod '+row.module+';').join('\n')+'\n');
const initializerProbe=['use serde_json::{json,Value};','use ported_runtime::literal_initializers::*;'];
for (const group of initializerModules) {
  initializerProbe.push('fn '+group.module+'_values() -> Vec<Value> { vec![');
  for (const item of group.items) initializerProbe.push('json!(['+JSON.stringify(item.name)
    +',super::snapshot(&'+group.module+'::'+item.symbol+'(), &mut Default::default())]),');
  initializerProbe.push('] }');
}
initializerProbe.push('pub fn inspect() -> Value { let mut out=serde_json::Map::new();',
  ...initializerModules.map(group=>'out.insert('+JSON.stringify(group.path)+'.into(),Value::Array('+group.module+'_values()));'),
  'Value::Object(out) }','');
output.set('runtime/examples/compare_exports/initializers.rs',initializerProbe.join('\n'));
const recordFunctions=[];
for (const [path,result] of recordFunctionBodies(typeSources,{recordsOnWire,branded,nativeContracts},
  {wireLayouts,packages:typePackages,eligible:nativePaths})) {
  const row=byPath.get(path), module=wireModuleId(path), target='runtime/src/record_functions/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(path));
  output.set(target,result.code);
  recordFunctions.push({path,module,gitBlob:row.blob,source,target,functions:result.functions});
  row.ruleIds.push('wire-record-functions');
  row.targets=[...(row.targets ?? []),target];
}
output.set('runtime/src/record_functions/value.rs',recordBodySupport());
output.set('runtime/src/record_functions/mod.rs',['mod value;',...recordFunctions.map(row=>'pub mod '+row.module+';'),''].join('\n'));
const linkedCalls=linkedScalarCalls(typeSources,{rust,scalarModules,partialScalars,branded,recordFunctions,moduleFacades,dataModules},
  {eligible:nativePaths,tracked:byPath,packages:typePackages,paths:clientPaths,buildInputs});
const errorFacades=nativeErrorFacades(typeSources,{rust,nativeContracts,recordsOnWire,branded,scalarModules,partialScalars,errorModules,initializerModules},
  {packages:typePackages,paths:clientPaths,tracked:byPath,eligible:nativePaths,buildInputs});
const errorFacadeModules=[];
for(const [path,{rust:body,exports,declarations,dependencies,initializers,runtimeImports,packageEntries}] of errorFacades.modules){
  const row=byPath.get(path),module=wireModuleId(path),target='runtime/src/error_module_facades/'+module+'.rs';
  const source=snapshots.get(path)??'upstream/error-classes/'+path;
  output.set(source,typeSources.get(path));output.set(target,body);
  errorFacadeModules.push({path,source,gitBlob:row.blob,target,module,exports,declarations,dependencies,initializers,runtimeImports,packageEntries});
  row.targets=[...new Set([...(row.targets??[]),target])];
  row.ruleIds.push('rust-module-facade');
  if (['requires-rule','queued','no-public-runtime-value'].includes(row.status)) {
    row.status='rust-facade-emitted';delete row.diagnostic;
  }
}
output.set('runtime/src/error_module_facades/mod.rs',errorFacadeModules.map(r=>'pub mod '+r.module+';').join('\n')+'\n');
const linkedBuildEvidence=linkedCalls.buildEvidence;
const nativePackageEdges=[...errorFacadeModules.flatMap(r=>r.packageEntries),...errorModules.flatMap(r=>r.classes.flatMap(c=>c.baseBinding?.packageEntries??[]))];
const linkedFunctions=[];
for (const [path,{code,whole,functions,dependencies}] of linkedCalls.modules) {
  const row=byPath.get(path), module=wireModuleId(path), target='runtime/src/linked_functions/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(path));
  output.set(target,code);
  linkedFunctions.push({path,module,gitBlob:row.blob,source,target,whole,functions,dependencies});
  row.ruleIds.push('rust-linked-functions');
  row.targets=[...new Set([...(row.targets ?? []),target])];
  if (whole && ['requires-rule','queued','no-public-runtime-value'].includes(row.status)) {
    row.status='rust-linked-emitted';
    delete row.diagnostic;
  }
}
output.set('runtime/src/linked_functions/mod.rs',[linkedScalarSupport(),...linkedFunctions.map(row=>'pub mod '+row.module+';'),''].join('\n'));
const predicateInputs=new Set(wireEligibleRecords.filter(row=>row.track==='runtime' &&
  ['requires-rule','queued','no-public-runtime-value'].includes(row.status)).map(row=>row.path));
const occupied=new Map();
for (const row of [...scalarModules,...recordFunctions,...linkedFunctions,...branded]) {
  if (!occupied.has(row.path)) occupied.set(row.path,new Set());
  for (const fn of row.functions) occupied.get(row.path).add(fn.name);
}
const predicates=nativePredicates(typeSources,{eligible:predicateInputs,occupied}), predicateModules=[];
for (const [path,{rust:code,functions}] of predicates.modules) {
  const row=byPath.get(path), module=wireModuleId(path), target='runtime/src/native_predicates/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(path));
  output.set(target,code);
  predicateModules.push({path,module,gitBlob:row.blob,source,target,functions});
  row.ruleIds.push('rust-json-predicates');
  row.targets=[...new Set([...(row.targets ?? []),target])];
}
output.set('runtime/src/native_predicates/mod.rs',[predicates.support,...predicateModules.map(row=>'pub mod '+row.module+';'),''].join('\n'));
for (const row of predicateModules) {
  if (!occupied.has(row.path)) occupied.set(row.path,new Set());
  for (const fn of row.functions) occupied.get(row.path).add(fn.name);
}
const consumers=predicateConsumers(typeSources,predicateModules,{eligible:predicateInputs,occupied,tracked:byPath,
  packages:typePackages,paths:clientPaths}), predicateConsumerModules=[];
for (const [path,{rust:code,functions}] of consumers.modules) {
  const row=byPath.get(path),module=wireModuleId(path),target='runtime/src/predicate_consumers/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,typeSources.get(path)); output.set(target,code);
  predicateConsumerModules.push({path,module,gitBlob:row.blob,source,target,functions});
  row.ruleIds.push('rust-predicate-consumers'); row.targets=[...new Set([...(row.targets??[]),target])];
}
output.set('runtime/src/predicate_consumers/mod.rs',[consumers.support,...predicateConsumerModules.map(row=>'pub mod '+row.module+';'),''].join('\n'));
const compositionCandidates=new Set(wireEligibleRecords.filter(row=>['requires-rule','queued','no-public-runtime-value'].includes(row.status)
  || ['rust-emitted','rust-data-emitted'].includes(row.status)&&!row.completePublicSurface).map(row=>row.path));
const compositions=publicTypeCompositions(compositionSources,{rust,recordsOnWire,nativeContracts,branded,scalarModules,partialScalars,moduleFacades},
  {eligible:nativePaths,tracked:byPath,packages:typePackages,candidates:compositionCandidates}), publicTypeModules=[];
for (const [path,{code,whole,types,values,dependencies}] of compositions.modules) {
  const row=byPath.get(path),module=wireModuleId(path),target='runtime/src/public_types/'+module+'.rs';
  const source=snapshots.get(path) ?? 'upstream/translated/scalar/'+module+'.ts';
  output.set(source,compositionSources.get(path)); output.set(target,code);
  publicTypeModules.push({path,module,gitBlob:row.blob,source,target,whole,types,values,dependencies});
  row.ruleIds.push('rust-composed-public-types'); row.targets=[...new Set([...(row.targets??[]),target])];
  if (whole) { row.status='rust-public-types-emitted'; delete row.diagnostic; }
}
output.set('runtime/src/public_types/mod.rs',[compositions.support??publicTypeSupport(compositions.methods),
  ...publicTypeModules.map(row=>'pub mod '+row.module+';'),''].join('\n'));
const dataCandidates=new Set([...compositionCandidates].filter(path=>byPath.get(path).status!=='rust-public-types-emitted'));
const closures=nativeDataClosures(typeSources,{branded,nativeContracts,recordsOnWire,publicTypeModules,
  partialScalars,scalarModules,forwardedScalars,initializerModules,dataModules,stringSets,errorModules,rust},
  {eligible:nativePaths,candidates:dataCandidates,packages:typePackages,tracked:byPath,paths:clientPaths,buildInputs});
function publishNativeModules(entries,registry,rule,candidates,completeStatus) {
  const modules=[];
  for (const [path,{rust:code,...metadata}] of entries) {
    const row=byPath.get(path),module=wireModuleId(path),target='runtime/src/'+registry+'/'+module+'.rs';
    const source=snapshots.get(path)??'upstream/translated/scalar/'+module+'.ts';
    output.set(source,typeSources.get(path)); output.set(target,code);
    modules.push({path,module,source,target,gitBlob:row.blob,...metadata});
    row.targets=[...new Set([...(row.targets??[]),target])];
    row.ruleIds.push(rule);
    if(metadata.whole && candidates.has(path)) {
      row.completePublicSurface=true;
      row.status=completeStatus;
      delete row.diagnostic;
    }
  }
  output.set('runtime/src/'+registry+'/mod.rs',modules.map(row=>'pub mod '+row.module+';').join('\n')+'\n');
  return modules;
}
const dataClosureModules=publishNativeModules(closures.modules,'data_closures','native-constant-modules',dataCandidates,'rust-data-emitted');
const dataClosureFragments=publishNativeModules(closures.fragments,'data_closure_fragments','native-constant-expressions',dataCandidates,'rust-data-emitted');
output.set('runtime/examples/data_closure_fragments.rs',nativeDataFragmentProbe(dataClosureFragments));
for (const owner of predicateConsumerModules) {
  if (!occupied.has(owner.path)) occupied.set(owner.path,new Set());
  for (const fn of owner.functions) occupied.get(owner.path).add(fn.name);
}
function publishNativeBodies(registry,rule,converted) {
  const modules=[];
  for (const [path,entry] of converted.modules) {
    const row=byPath.get(path),module=wireModuleId(path),target='runtime/src/'+registry+'/'+module+'.rs';
    const source=snapshots.get(path)??'upstream/translated/scalar/'+module+'.ts';
    output.set(source,typeSources.get(path));output.set(target,entry.rust);
    row.targets=[...new Set([...(row.targets??[]),target])];row.ruleIds.push(rule);
    modules.push({path,module,gitBlob:row.blob,source,target,outputHash:createHash('sha256').update(entry.rust).digest('hex'),functions:entry.functions,dependencies:entry.dependencies??[]});
    if (!occupied.has(path)) occupied.set(path,new Set());
    for (const fn of entry.functions) occupied.get(path).add(fn.name);
  }
  output.set('runtime/src/'+registry+'/mod.rs',[converted.support,...modules.map(r=>'pub mod '+r.module+';'),''].join('\n'));
  return modules;
}
const publicConsumers=publicRecordConsumers(compositionSources,compositions,{eligible:nativePaths,packages:typePackages,occupied});
const publicConsumerModules=publishNativeBodies('public_record_consumers','native-public-consumers',publicConsumers);
const nativeValues=nativeValueBodies(typeSources,{eligible:predicateInputs,occupied});
const nativeValueModules=publishNativeBodies('native_value_bodies','native-conditional-values',nativeValues);
const importCandidates=new Set([...compositionCandidates].filter(path=>{
  const row=byPath.get(path);
  return ['requires-rule','queued','no-public-runtime-value'].includes(row.status)||
    ['rust-emitted','rust-data-emitted'].includes(row.status)&&!row.completePublicSurface;
}));
const imports=nativeImportModules(typeSources,{rust,branded,nativeContracts,recordsOnWire,publicTypeModules,scalarModules,partialScalars,
  recordFunctions,linkedFunctions,predicateModules,predicateConsumerModules,nativeValueModules,publicConsumerModules,dataModules,
  dataClosureModules,dataClosureFragments,errorModules,errorFacadeModules,moduleFacades},
  {eligible:nativePaths,candidates:importCandidates,tracked:byPath,packages:typePackages,paths:clientPaths,buildInputs,generated:output});
const importModules=publishNativeModules(imports.modules,'import_modules','native-module-imports',importCandidates,'rust-imports-emitted');
const core=nodeCoreModules(typeSources,{candidates:importCandidates,eligible:nativePaths,tracked:byPath,packages:typePackages,
  buildInputs,hostSolution,hostDeclarations:hostProjects.declarations,publicTypeModules});
const coreModules=publishNativeModules(core.modules,'node_core_modules','native-node-core',importCandidates,'rust-node-core-emitted');
output.set('runtime/src/node_core_modules/mod.rs',core.support+'\n'+coreModules.map(r=>'pub mod '+r.module+';').join('\n')+'\n');
output.set('runtime/examples/node_core.rs',nodeCoreProbe(coreModules));
const coreInputs=core.inputs.map(path=>{
  const source=path===hostSolutionRow.path?hostSolutionRow.source:'upstream/node-core/'+path;
  const raw=path===hostSolutionRow.path?hostSolution:typeSources.get(path)??buildInputs.get(path);
  if(!raw)throw Error('Missing native core compiler input: '+path);
  output.set(source,raw);
  return {path,source,gitBlob:byPath.get(path).blob};
});
const byteGuards=nativeByteGuards(typeSources,{eligible:nativePaths,candidates:importCandidates,
  tracked:byPath,buildInputs,hostDeclarations:hostProjects.declarations,errorModules,initializerModules});
const byteGuardModules=publishNativeModules(byteGuards.modules,'byte_guards','native-byte-guards',
  importCandidates,'rust-byte-guards-emitted');
output.set('runtime/src/byte_guards/mod.rs',byteGuards.support+'\n'+byteGuardModules.map(r=>'pub mod '+r.module+';').join('\n')+'\n');
output.set('runtime/examples/byte_guards.rs',byteGuardProbe(byteGuardModules));
const byteGuardInputs=byteGuards.inputs.map(path=>{
  const source='upstream/native-byte-guards/'+path;
  const raw=typeSources.get(path)??buildInputs.get(path);
  if(!raw)throw Error('Missing native byte guard input: '+path);
  output.set(source,raw);
  return {path,source,gitBlob:byPath.get(path).blob};
});
const latestObservers=nativeLatestObservers(typeSources,{eligible:nativePaths,
  hostDeclarations:hostProjects.declarations,tracked:byPath});
const latestObserverModules=publishNativeModules(latestObservers.modules,'latest_observers',
  'native-latest-observers',nativePaths,'rust-latest-observers-emitted');
output.set('runtime/src/latest_observers/mod.rs',latestObserverRegistry(latestObservers.support,latestObserverModules));
output.set('runtime/examples/latest_observers.rs',latestObserverProbe(latestObserverModules));
const latestObserverInputs=latestObservers.inputs.map(path=>{
  const source='upstream/native-latest-observers/'+path;
  const raw=typeSources.get(path);
  if(!raw)throw Error('Missing native observer input: '+path);
  output.set(source,raw);
  return {path,source,gitBlob:byPath.get(path).blob};
});
const errnoPredicates=nativeErrnoPredicates(typeSources,{eligible:nativePaths,
  hostDeclarations:hostProjects.declarations,tracked:byPath});
const errnoPredicateModules=publishNativeModules(errnoPredicates.modules,'errno_predicates',
  'native-errno-predicates',nativePaths,'rust-errno-predicates-emitted');
output.set('runtime/src/errno_predicates/mod.rs',errnoRegistry(errnoPredicates.support,errnoPredicateModules));
output.set('runtime/examples/errno_predicates.rs',errnoPredicateProbe(errnoPredicateModules));
const errnoPredicateInputs=errnoPredicates.inputs.map(path=>{
  const source='upstream/native-errno-predicates/'+path;
  output.set(source,typeSources.get(path));
  return {path,source,gitBlob:byPath.get(path).blob};
});
const knownImportSources=new Map([...adapted,...client,...rust,...branded,...nativeContracts,...recordsOnWire,...publicTypeModules,...linkedFunctions,
  ...scalarModules,...partialScalars,...moduleFacades,...dataModules,...dataClosureModules,...dataClosureFragments,...importModules]
  .filter(row=>row.source&&output.has(row.source)).map(row=>[row.path,row.source]));
const importSources=nativeImportSourcePaths(importModules).map(path=>{
  const source=knownImportSources.get(path)??'upstream/native-imports/'+path;
  if(!output.has(source)){
    const raw=typeSources.get(path)??buildInputs.get(path)??resourceInputs.get(path)?.raw;
    if(!raw)throw Error('Missing pinned native import input: '+path);
    output.set(source,raw);
  }
  return {path,source,gitBlob:byPath.get(path).blob};
});
const linkedBuildInputs=[...new Set([...linkedBuildEvidence,...nativePackageEdges,...dataClosureModules.flatMap(r=>r.packageEntries),...importModules.flatMap(r=>r.packageEntries)].flatMap(e=>e.inputs))].sort().map(path=>{
  const source='upstream/native-build/'+path;
  output.set(source,buildInputs.get(path));
  return {path,source,gitBlob:byPath.get(path).blob};
});
output.set('runtime/src/attachment_store/compression_contract.rs',compressionContract(typeSources));
output.set('runtime/src/raster/request_contract.rs',requestContract(typeSources));
output.set('runtime/src/raster/geometry.rs',lowerGeometry(typeSources.get(geometryPath).toString()));
output.set('runtime/src/raster/contract.rs',rasterPolicy(typeSources));
output.set('runtime/src/attachment_store/contract.rs',publicationContract(typeSources));
output.set('runtime/src/image_store/contract.rs',imageReadContract(typeSources.get(imageStorePath)));
const remoteCodes = remoteErrors(typeSources, typePackages);
output.set('runtime/src/remote_details.rs', renderRemoteErrors(remoteCodes));
const remoteOwners = [];
for (const path of new Set(remoteCodes.map(entry => entry.path))) {
  const row = byPath.get(path);
  if (!row.ruleIds.includes('remote-error-map')) row.ruleIds.push('remote-error-map');
  if (remoteCodes.some(e => e.path === path && e.whole) && ['requires-rule','queued','no-public-runtime-value'].includes(row.status)) {
    row.status = 'rust-remote-errors-emitted';
    row.targets = ['runtime/src/remote_details.rs'];
  }
  row.remoteDetails = remoteCodes.filter(entry => entry.path === path).map(({code, pending}) => ({code, pending}));
  const source = 'upstream/adapters/' + path;
  output.set(source, typeSources.get(path));
  remoteOwners.push({path, source, gitBlob:row.blob});
}
const brandLabels = [...new Set(branded.flatMap(row => row.types.map(b => b.label)))].sort();
output.set('runtime/src/brands/mod.rs', '#![allow(non_camel_case_types)]\n'
  + brandLabels.map(label => 'pub enum B_' + label + ' {}').join('\n') + '\n'
  + branded.map(row => 'pub mod ' + row.module + ';').join('\n') + '\n');
output.set('runtime/src/wire_records/mod.rs', recordsOnWire.map(row => 'pub mod ' + row.module + ';').join('\n') + '\n');
output.set('runtime/src/contracts/mod.rs', nativeContracts.map(row => 'pub mod ' + row.module + ';').join('\n') + '\n');
const checkBrands = ['use ported_runtime::{brands::*,wire::WireText};', 'pub fn inspect() -> usize {', 'let mut count = 0;'];
for (const row of branded) for (const factory of row.functions) {
  const call = row.module + '::f_' + factory.name;
  if (factory.primitive === 'String') checkBrands.push('for raw in [&[][..], &[0u16, 65, 0xd800, 0xffff][..]] { assert_eq!(' + call + '(WireText(raw.to_vec())).into_inner().0, raw); }');
  else checkBrands.push('for raw in [0.0f64, -0.0, -1.5, f64::INFINITY, f64::NEG_INFINITY, f64::from_bits(0x7ff8000000000001)] { assert_eq!(' + call + '(raw).into_inner().to_bits(), raw.to_bits()); }');
  checkBrands.push('count += 1;');
}
output.set('runtime/examples/compare_exports/brands.rs', [...checkBrands, 'count', '}', ''].join('\n'));
const compareContracts = [
  'use ported_runtime::contracts::*;',
  'use serde_json::{json, Value};',
  'fn strings<T>(all: &[T], label: impl Fn(T) -> &\'static str) -> Vec<String> where T: Copy + PartialEq + serde::Serialize + serde::de::DeserializeOwned {',
  '    let mut result = Vec::new();',
  '    for &v in all { let text = label(v); assert_eq!(json!(v), json!(text)); assert!(serde_json::from_value::<T>(json!(text)).unwrap() == v); result.push(text.to_owned()); }',
  '    let mut outside = String::new(); while result.contains(&outside) { outside.push_str("_"); }',
  '    assert!(serde_json::from_value::<T>(json!(outside)).is_err());',
  '    result.sort_by(|a,b| a.encode_utf16().cmp(b.encode_utf16())); result',
  '}', 'pub fn inspect() -> Value { let mut result = serde_json::Map::new();',
  ...nativeContracts.map(row => 'result.insert(' + JSON.stringify(row.path) + '.into(), json!({' +
    row.types.map(n => JSON.stringify(n) + ': strings(' + row.module + '::T_' + n + '::ALL, ' + row.module + '::T_' + n + '::as_str)').join(',') + '}));'),
  'Value::Object(result)', '}'
];
output.set('runtime/examples/compare_exports/contracts.rs', compareContracts.join('\n') + '\n');
output.set('runtime/src/data_modules/mod.rs', dataModules.map(row => 'mod ' + row.module + ';').join('\n')
  + '\npub fn lookup(path: &str) -> Option<(&\'static str, crate::data_values::Declarations, &\'static [&\'static str])> {\n    match path {\n'
  + dataModules.map(row => '        ' + JSON.stringify(row.path) + ' => Some((' + JSON.stringify(row.path) + ', ' + row.module + '::DECLARATIONS, &[' + [...new Set(Object.values(row.imports))].map(p => JSON.stringify(p)).join(', ') + '])),').join('\n')
  + '\n' + dataClosureModules.map(row=>'        '+JSON.stringify(row.path)+' => Some(('+JSON.stringify(row.path)+', crate::data_closures::'+row.module+'::DECLARATIONS, &['+row.dependencies.map(p=>JSON.stringify(p)).join(', ')+'])),').join('\n')
  + '\n        _ => None,\n    }\n}\n');
output.set('runtime/src/translated/mod.rs', rust.map(r => 'pub mod ' + r.module + ';').join('\n') + '\n');
output.set('runtime/src/literal_sets/mod.rs', stringSets.map(s => 'pub mod ' + s.module + ';').join('\n') + '\n');
const preload = convertElectronPreloads(typeSources,{adapters,generated:output,readPort:path=>readFileSync(resolve(root,path),'utf8')});
for (const [target,code] of preload.outputs) output.set(target,code);
for (const path of new Set([...preload.wrappers,...(preload.listeners ?? [])].map(w=>w.path))) byPath.get(path).ruleIds.push('electron-preload-forwarder');
const preloadBindings={wrappers:preload.wrappers,listeners:preload.listeners ?? [],diagnostics:preload.diagnostics};
const ipcContracts=electronIpcContracts(typeSources,{packages:typePackages,paths:clientPaths,adapters,
  readPort:path=>readFileSync(resolve(root,path),'utf8')});
if(shortcutRecordingAlias&&
  !ipcContracts.pairs.some(pair=>pair.status==='typed'&&pair.command==='shortcuts_recording')){
  throw Error('The mounted shortcut recording command lost its generated type aliases');
}
output.set(electronIpcTarget,ipcContracts.rust);
const ipcSignatures={target:electronIpcTarget,pairs:ipcContracts.pairs,diagnostics:ipcContracts.diagnostics};
const ipcLowering=electronIpcBodies(typeSources,{pairs:ipcContracts.pairs,readPort:path=>readFileSync(resolve(root,path),'utf8')});
output.set(electronIpcBodiesTarget,ipcLowering.rust);
const ipcBodies={target:electronIpcBodiesTarget,bodies:ipcLowering.bodies,diagnostics:ipcLowering.diagnostics};
for (const path of new Set(ipcBodies.bodies.map(body=>body.path))) {
  const row=byPath.get(path);
  output.set('upstream/adapters/'+path,typeSources.get(path));
  row.ruleIds.push('electron-ipc-body-fragments');
  row.targets=[...new Set([...(row.targets ?? []),electronIpcBodiesTarget])];
}
const cleanup=electronCleanup(typeSources,{readPort:path=>output.get(path)?.toString()??readFileSync(resolve(root,path),'utf8')});
output.set(cleanup.target,cleanup.code);
const cleanupInputs=[...electronCleanupSources].map(path=>{
  const row=byPath.get(path);
  const source='upstream/electron-cleanup/'+path;
  output.set(source,typeSources.get(path));
  row.ruleIds.push('electron-cleanup');
  return {path,source,gitBlob:row.blob};
});
const cleanupBindings={target:cleanup.target,bindings:cleanup.bindings,census:cleanup.census,inputs:cleanupInputs};
const factoryEligible=new Set([...nativePaths].filter(path=>['requires-rule','queued','no-public-runtime-value','adapted-scope'].includes(byPath.get(path).status)));
const factories=nativeFactoryModules(typeSources,factoryEligible);
for(const [target,content] of factories.files)output.set(target,content);
const factorySources=nativeFactorySourcePaths(factories.modules,factories.tables).map(path=>{
  const source='upstream/factory-modules/'+path;
  output.set(source,typeSources.get(path)??buildInputs.get(path)??git(['show',baseline.revision+':'+path]));
  return {path,source,gitBlob:byPath.get(path).blob};
});
const factoryModules=factories.modules.map(row=>{
  const product=byPath.get(row.path);
  product.targets=[...new Set([...(product.targets??[]),row.target])];
  product.ruleIds.push('native-factory-modules');
  product.status='rust-factory-emitted';
  delete product.diagnostic;
  return {...row,source:'upstream/factory-modules/'+row.path};
});
const memberCandidates=new Set([...nativePaths].filter(path=>
  ['requires-rule','queued','no-public-runtime-value','adapted-scope'].includes(byPath.get(path).status)));
for(const owner of [...coreModules,...importModules,...moduleFacades,...errorFacadeModules,...partialScalars]){
  const names=occupied.get(owner.path)??new Set();
  for(const item of [...(owner.functions??[]),...(owner.exports??[])])names.add(item.name);
  occupied.set(owner.path,names);
}
const hostFunctions=hostFunctionBodies(typeSources,hostProjects.declarations,memberCandidates,hostProjects.projects,{occupied,packages:typePackages});
for(const [target,code] of hostFunctions.files)output.set(target,code);
const hostFunctionModules=hostFunctions.modules.map(entry=>{
  const source='upstream/host-functions/'+entry.path;
  const row=byPath.get(entry.path);
  output.set(source,typeSources.get(entry.path));
  row.targets=[...new Set([...(row.targets??[]),entry.target])];
  row.ruleIds.push('native-host-function-bodies');
  return {...entry,source};
});
const pathSources=new Map(hostProjects.declarations.filter(row=>nativePathInput(row.path)).map(row=>[row.path,typeSources.get(row.path)]));
const pathCalls=nativePathCalls(pathSources,hostProjects.declarations);
output.set(nativePathTarget,pathCalls.code);
for(const input of pathCalls.inputs){
  if(byPath.get(input.path)?.blob!==input.gitBlob)throw Error('Native path input differs: '+input.path);
  output.set(input.source,pathSources.get(input.path));
}
for(const owner of pathCalls.rows){
  const row=byPath.get(owner.path);
  row.ruleIds.push('native-path-calls');
  row.targets=[...new Set([...(row.targets??[]),nativePathTarget])];
}
const {nativeHostModules}=await import('./native-host-modules.mjs');
const {nativeJsonSchemas,nativeJsonSchemaInput}=await import('./native-json-schema.mjs');
const jsonInputs=new Set(records.filter(r=>r.track==='runtime'&&nativeJsonSchemaInput(r.path)).map(r=>r.path));
const jsonSchemas=nativeJsonSchemas(typeSources,{eligible:jsonInputs,upstreamLock});
output.set(jsonSchemas.target,jsonSchemas.code);
for(const r of jsonSchemas.inputs){
  if(byPath.get(r.path)?.blob!==r.gitBlob)throw Error('Schema input differs from inventory: '+r.path);
  output.set(r.source,typeSources.get(r.path));
}
for(const r of jsonSchemas.rows){
  const row=byPath.get(r.path);
  row.ruleIds.push('native-json-schema');
  row.targets=[...new Set([...(row.targets??[]),jsonSchemas.target])];
}
const hostModuleRegistry={rust,scalarModules,partialScalars,branded,dataModules,recordFunctions,moduleFacades,publicTypeModules,
  nativeContracts,hostFunctionModules,linkedFunctions,nativeValueModules,publicConsumerModules,predicateModules,predicateConsumerModules,
  coreModules,dataClosureModules,importModules};
const nativeHost=nativeHostModules(typeSources,hostModuleRegistry,{eligible:nativePaths,candidates:memberCandidates,
  packages:typePackages,tracked:byPath,paths:clientPaths,buildInputs,hostDeclarations:hostProjects.declarations,projects:hostProjects.projects});
for(const [target,bytes] of nativeHost.files)output.set(target,bytes);
const nativeHostEntries=[...nativeHost.modules].map(([path,{rust:body,...entry}])=>{
  const row=byPath.get(path),source='upstream/native-host-modules/'+path;
  row.targets=[...new Set([...(row.targets??[]),entry.target])];
  row.ruleIds.push('native-typed-host-modules');
  if(entry.whole){
    row.completePublicSurface=true;
    row.status='rust-typed-host-module-emitted';
    delete row.diagnostic;
  }
  return {path,source,...entry};
});
const nativeHostPaths=new Set([...nativeHostEntries.flatMap(row=>row.inputs),...nativeHost.buildEvidence.flatMap(edge=>edge.inputs)]);
const nativeHostInputs=[...nativeHostPaths].sort().map(path=>{
  const row=byPath.get(path),source='upstream/native-host-modules/'+path;
  const bytes=typeSources.get(path)??buildInputs.get(path);
  if(!row||bytes===undefined)throw Error('Missing native host module input '+path);
  output.set(source,bytes);
  return {path,source,gitBlob:row.blob};
});
const members=compilerMemberBodies(typeSources,sourceProjects.declarations,memberCandidates,sourceProjects.projects);
for(const [path,code] of members.files)output.set(path,code);
const compilerMembers=members.modules.map(row=>{
  const source='upstream/compiler-members/'+row.path;
  output.set(source,typeSources.get(row.path));
  const product=byPath.get(row.path);
  product.targets=[...new Set([...(product.targets??[]),row.target])];
  product.ruleIds.push('native-inferred-member-bodies');
  if(!usedProjectConfigs.has(row.project)){
    const target='upstream/project-declarations/'+row.project;
    output.set(target,git(['show',baseline.revision+':'+row.project]));
    usedProjectConfigs.set(row.project,{path:row.project,source:target,gitBlob:byPath.get(row.project).blob});
  }
  return {...row,source};
});
const settingsRegistration=settingsPlugin(typeSources.get(settingsPluginPath).toString(),typeSources.get(accountNoticeSource));
for(const dep of settingsRegistration.targets) if(!output.has(dep)&&!existsSync(resolve(root,dep))) throw Error('Missing settings dependency '+dep);
output.set(settingsPluginTarget,settingsRegistration.code);
output.set(quotaNoticeTarget,quotaNoticeEvent(typeSources.get(quotaNoticeSource)));
output.set(quotaHostTarget,quotaNoticeHost(typeSources.get(quotaHostSource)));
for (const [target, code] of rowMarqueeFiles(typeSources)) {
  if (target.endsWith('.svelte')) compile(code, {filename: target, generate: 'client'});
  output.set(target, code);
}
for(const [target,code] of statisticsFiles(typeSources)) {
  if(target.endsWith('.svelte'))compile(code,{filename:target,generate:'client'});
  output.set(target,code);
}
const completeClients=new Map([...slotTypes.map(r=>[r.path,r.js]),...client.map(r=>[r.path,r.target]),...browserValues.filter(r=>r.whole).map(r=>[r.path,r.target]),
  ...adapted.filter(r=>r.coverage==='full'&&r.browserModule).map(r=>[r.path,r.browserModule.target])]);
const projectionOccupied=new Map([...occupied].map(([path,names])=>[path,new Set(names)]));
for(const row of [...hostFunctionModules,...compilerMembers,...nativeHostEntries,...coreModules]){
  const taken=projectionOccupied.get(row.path)??new Set();
  for(const fn of [...row.functions??[],...row.bodies??[]])taken.add(fn.name);
  projectionOccupied.set(row.path,taken);
}
const multiInput=multiInputProjections(typeSources,nativePaths,projectionOccupied);
const multiInputModules=publishNativeBodies('multi_input_projections','multi-input-projections',multiInput);
const pathExpressionInputs=records.filter(isPathOwner).map(r=>({path:r.path,gitBlob:r.blob,source:'upstream/path-expressions/'+r.path}));
const expressionSources=new Map(pathExpressionInputs.map(r=>[r.path,typeSources.get(r.path)]));
const pathExpressions=productPathExpressions(expressionSources,hostProjects,{scalarModules,linkedFunctions,hostFunctionModules,nativeHostEntries,nativeValueModules,
  recordFunctions,publicConsumerModules,predicateModules,predicateConsumerModules,importModules,compilerMembers,coreModules,branded,
  nativePathRows:pathCalls.rows,nativePathInputs:pathCalls.inputs});
for(const r of pathExpressionInputs)output.set(r.source,expressionSources.get(r.path));
for(const [target,code] of pathExpressions.files)output.set(target,code);
for(const e of pathExpressions.rows){
  const row=byPath.get(e.path);
  row.ruleIds.push('native-path-expressions');
  row.targets=[...new Set([...(row.targets??[]),e.target])];
}
for(const [target,code] of lookups.files)output.set(target,code);
const stringLookupRows=lookups.rows.map(owner=>{
  const source='upstream/string-lookups/'+owner.path, r=byPath.get(owner.path);
  output.set(source,typeSources.get(owner.path));
  r.ruleIds.push('native-string-lookups');
  r.targets=[...new Set([...(r.targets??[]),owner.target])];
  return {...owner,source};
});
output.set('runtime/examples/string_lookups.rs',lookupProbe(lookups.rows));
const iconOwner=lookups.rows.find(r=>r.path==='packages/boot/app-boot/src/package-meta.ts');
output.set(displayTextTarget,packageDisplayText(typeSources.get(displayTextPath),typeSources.get(displayProfilePath)));
output.set('runtime/src/package_icon_policy.rs',iconTableContract(iconOwner,typeSources.get(iconOwner.path)));
output.set(startupEntryTarget,startupEntryContract(new Map(startupEntrySources.map(path=>[path,output.get('upstream/adapters/'+path)]))));
output.set(recomposeTarget,profileRecompositionContract(typeSources.get(recomposeSource)));
output.set(liveToolTarget,liveToolContract(typeSources.get(liveToolSource)));
output.set(languageRowTarget,languageRow(typeSources.get(languageRowSource).toString()));
output.set(systemMessageTarget,systemMessageContract(typeSources));
output.set(messageOwnerTarget,messageOwnerContract(typeSources));
output.set(retiredSyntaxTarget,retiredSyntaxContract(typeSources));
output.set(bootPatchInputsTarget,bootPatchInputsContract(typeSources));
output.set(platformMetadataTarget,platformMetadataContract(typeSources.get(platformMetadataSource)));
output.set(toolResultTarget,toolResultContract(typeSources));
output.set(trajectoryTimelineTarget,trajectoryTimelineControls(typeSources.get(trajectoryTimelineSource)));
for (const [path,code] of trajectoryToolbarFiles(typeSources.get(trajectoryToolbarSource))) output.set(path,code);
for (const [source,compileCell] of [[trajectoryCellSource,trajectoryCellFiles], [trajectoryRecordSource,trajectoryRecordTypes],
  [trajectoryTableSource,trajectoryTokenRowsFiles],[trajectoryUsageViewSource,trajectoryRequestNumbersFiles],
  [timingSource,trajectoryTimingFiles],
  [resultViewSource,trajectoryResultViewFiles],
  [resultOwnerSource,trajectoryResultOwnerFiles]]) {
  for (const [path,code] of compileCell(typeSources.get(source))) output.set(path,code);
}
output.set(profileConditionTarget,profileConditionContract(new Map(profileConditionSources.map(path=>[path,output.get('upstream/adapters/'+path)]))));
const textTables=nativeTextTables(typeSources,{eligible:nativePaths,packages:typePackages,registries:{nativeContracts,publicTypeModules},rustSources:output});
const nativeTextTableModules=[...textTables.modules.values()];
output.set('runtime/examples/native_text_tables.rs',nativeTextTableRustProbe(nativeTextTableModules));
const nativeTextTableInputs=[...new Set(nativeTextTableModules.flatMap(r=>[r.path,...r.dependencies]))].sort().map(path=>{
  const raw=typeSources.get(path)??resourceInputs.get(path)?.raw;
  const source='upstream/native-text-tables/'+path;
  output.set(source,raw);
  return {path,gitBlob:byPath.get(path).blob,source};
});
for(const [target,code] of textTables.files)output.set(target,code);
for(const owner of nativeTextTableModules){
  const r=byPath.get(owner.path);
  if(r.blob!==owner.gitBlob||!owner.whole)throw Error('Incomplete text table module '+owner.path);
  r.status='rust-text-table-emitted';delete r.diagnostic;
  r.ruleIds.push('native-text-tables');
  r.targets=[...new Set([...(r.targets??[]),owner.target])];
}
const configuredHosts=configuredHostPlugins({sources:typeSources,resources:resourceInputs,builds,hostRoles:hostPaths,syncedConfigRows,
  projects:[...hostProjects.projects,...sourceProjects.projects],declarations:[...hostProjects.declarations,...sourceProjects.declarations]});
output.set(configuredHostTarget,configuredHosts.code);
for(const plugin of configuredHosts.rows){
  output.set('upstream/configured-host-builds/'+plugin.build,builds.get(plugin.build));
  const row=byPath.get(plugin.path);
  row.targets=[...new Set([...(row.targets??[]),configuredHostTarget])];
  row.ruleIds.push('configured-host-entry');
}
const packageClients=packagedModules(root,output,resourceInputs,baseline.revision,syncedConfigs,new Set(adapted.flatMap(row=>row.targets)),
  {builds,preset:typeSources.get(clientBuildPreset),complete:completeClients,hosts:[...hostFaces,...configuredHosts.rows],styles:compiledStyleTargets});
const packageClientInputs=[...new Set([clientBuildPreset,...packageClients.flatMap(r=>[r.config,r.manifest])])].map(path=>{
  const source='upstream/client-bundles/'+path;
  output.set(source,typeSources.get(path)??builds.get(path)??resourceInputs.get(path)?.raw);
  return {path,source,gitBlob:byPath.get(path).blob};
});
for(const owner of cssTypes.owners){
  const r=byPath.get(owner.path);
  if(!['queued','review','client-preserved'].includes(r.status))throw Error('Conflicting stylesheet declaration owner: '+r.path+' '+r.status);
  r.status='client-preserved';
  r.verbatim=true;
  r.ruleIds.push('stylesheet-declarations');
  r.targets=[...new Set([...(r.targets??[]),owner.target,...owner.assets.filter(a=>a.declaration).map(a=>a.declaration)])];
}
const styleDeclarationOwners=new Map(cssTypes.owners.map(r=>[r.path,r]));
const styleRoots=new Set([...styleDeclarationOwners.keys()].map(path=>path.slice(0,path.indexOf('/src/'))));
const styleTypeInputs=[...styleTypeSources.keys()].filter(path=>styleRoots.has(path.slice(0,path.indexOf('/src/'))));
const styleDeclarationInputs=[...new Set([...styleTypeInputs,...cssTypes.configs])].sort().map(path=>{
  const raw=styleTypeSources.get(path)??styleTypeConfigs.get(path);
  const known=[styleDeclarationOwners.get(path)?.target,...['upstream/adapters/','upstream/client/','upstream/native-host-modules/','upstream/project-declarations/','upstream/native-build/'].map(base=>base+path)];
  const source=known.find(t=>t&&output.has(t)&&Buffer.from(output.get(t)).equals(raw))??'upstream/style-types/'+path;
  output.set(source,raw);
  return {path,gitBlob:byPath.get(path).blob,source};
});
output.set('upstream/translated.json', json({
  revision:baseline.revision, rust, svelte, adapted, client, browserLibraryLock, dataModules, dataClosureModules, dataClosureFragments, dataClosureCoverage:closures.coverage, cleanupBindings, factoryModules, factoryTables:factories.tables, factorySources, importModules, importSources, importCoverage:imports.coverage, hostFaces,
  configuredHostPlugins:configuredHosts.rows,syncedConfigRows, nativeContracts, browserValues, browserTypes, pageTypeGraph, localeGraph, gatewayTypeGraph,
  remoteGraph, testHelpers:[...pinnedTestHelpers.values()], headerInputs, desktopReleaseInputs, inferenceSources, iconModules, styles,
  recordsOnWire, scalarModules, partialScalars, forwardedScalars, initializerModules, moduleFacades,
  recordFunctions, linkedFunctions, linkedBuildEvidence, linkedBuildInputs, linkedCallCoverage:linkedCalls.coverage, compilerMembers, predicateModules, predicateCoverage:predicates.coverage,
  predicateConsumerModules,predicateConsumerCoverage:consumers.coverage,publicTypeModules,nativeValueModules,publicConsumerModules,packageClients,packageClientInputs,
  hostProjectBuild,coreModules,coreInputs,hostFunctionModules,hostFunctionCoverage:hostFunctions.coverage,nativeHostEntries,nativeHostInputs,nativeHostCoverage:nativeHost.coverage,componentTypeFragments,projectedControlExports:projectedControlBarrel.exports,
  byteGuardModules,byteGuardInputs,byteGuardCoverage:byteGuards.coverage,
  latestObserverModules,latestObserverInputs,latestObserverCoverage:latestObservers.coverage,
  errnoPredicateModules,errnoPredicateInputs,errnoPredicateCoverage:errnoPredicates.coverage,
  multiInputModules,multiInputCoverage:multiInput.coverage,
  pathExpressionInputs,pathExpressionRows:pathExpressions.rows,pathExpressionCoverage:pathExpressions.coverage,pathExpressionBindings:pathExpressions.bindings,
  nativeTextTableModules,nativeTextTableInputs,
  stylesheetDeclarations:cssTypes.owners,stylesheetSourceOptions:cssTypes.unchecked,styleDeclarationInputs,
  stringLookupRows,stringLookupCoverage:lookups.coverage,
  nativePathRows:pathCalls.rows,nativePathInputs:pathCalls.inputs,nativePathMounts:pathCalls.mounted,nativePathCoverage:pathCalls.coverage,
  nativeJsonSchemaRows:jsonSchemas.rows,nativeJsonSchemaInputs:jsonSchemas.inputs,nativeJsonSchemaCoverage:jsonSchemas.coverage,
  originalProjectBuild:{typeInputs:typeGraphInput.reference,inputs:sourceProjects.inputs,workspace:projectBuildInputs,directProjects:directProjects.length,unbuiltDirectProjects,projects:[...usedProjectConfigs.values()],successfulProjects:sourceProjects.projects.length,emittedSources:sourceProjects.declarations.length,failed:sourceProjects.failed,providers:sourceProjects.providers,conflicts:sourceProjects.conflicts},
  slotTypes,controlTypeModules,presentationTypeLock,retainedValueOwners,projectionFacades,existingBrowserForwards,projectionProofInputs,browserOriginalChecks,projectCheckedHelpers,projectCheckedPackageInputs,browserSourceInputs,browserStyles,checkedTypeFiles:[...checkedTypeFiles].sort(([a],[b])=>a.localeCompare(b)),
  uiProjections, supplementalUi, mountedViews, preloadBindings, ipcSignatures, ipcBodies,
  pluginConfigs, errorModules, errorFacadeModules, branded, resources, presentations, controlComponents, settingsComponents,
  stringSets, remoteCodes, remoteOwners,
}));
const counts = Object.create(null);
for (const row of records) {
  const group = counts[row.track] ??= Object.create(null);
  group[row.status] = (group[row.status] ?? 0) + 1;
}
output.set('inventory/all-files.json', json({ revision: baseline.revision, count: records.length, counts, rules, files: records }));
for (const entry of adapted) {
  if (!entry.targets.every(t => output.has(t) || existsSync(resolve(root,t)))) throw Error('missing adapter: ' + entry.path);
}
requireCurrentBrowserLinks(output,adapters.values(),browserValues);
finishPhase('nativeConversionAndRegistration');
const previousManifest=resolve(root,'upstream/translated.json');
const previous=existsSync(previousManifest)?JSON.parse(readFileSync(previousManifest,'utf8')):{};
const priorValues=previous.browserValues??[];
// Stage all parsing and compilation before publishing. Identical reruns leave files untouched.
for (const [path, data] of output) {
  const dest = resolve(root, path), bytes = Buffer.from(data);
  if (existsSync(dest) && readFileSync(dest).equals(bytes)) continue;
  mkdirSync(dirname(dest), { recursive: true });
  const temp = dest + '.' + randomUUID() + '.tmp';
  try { writeFileSync(temp, bytes, { flag: 'wx' }); renameSync(temp, dest); }
  finally { rmSync(temp, { force: true }); }
}
for (const prev of priorValues) {
  if (!prev.runtimeLinks || !unusedValueOutputs.has(prev.target) || output.has(prev.target)) continue;
  const dest=resolve(root,prev.target);
  if (existsSync(dest) && readFileSync(dest).equals(Buffer.from(unusedValueOutputs.get(prev.target)))) rmSync(dest);
}
// A typed owner can supersede an older JSON-domain implementation. Remove
// only the exact former generated output, including pre-hash manifests.
for(const prev of previous.nativeValueModules??[]) {
  if(output.has(prev.target)||prev.target!=='runtime/src/native_value_bodies/'+wireModuleId(prev.path)+'.rs') continue;
  const dest=resolve(root,prev.target);
  if(!existsSync(dest)) continue;
  const bytes=readFileSync(dest);
  if (prev.outputHash) {
    if (createHash('sha256').update(bytes).digest('hex')!==prev.outputHash) continue;
  } else {
    if(byPath.get(prev.path)?.blob!==prev.gitBlob) continue;
    const one=new Map([[prev.path,typeSources.get(prev.path)]]);
    const all=nativeValueBodies(one).modules.get(prev.path);
    if(!all) continue;
    const keep=new Set(prev.functions.map(f=>f.name));
    const occupied=new Map([[prev.path,new Set(all.functions.map(f=>f.name).filter(n=>!keep.has(n)))]]);
    const old=nativeValueBodies(one,{occupied}).modules.get(prev.path);
    if(!old||!bytes.equals(Buffer.from(old.rust))) continue;
  }
  rmSync(dest);
}
finishPhase('publish');
console.log(json({ files: records.length, counts, timingsSeconds }));
