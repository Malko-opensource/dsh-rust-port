import {compareJobOutputRing} from './reference-job-output-ring.mjs';
import {compareJobOutputPump} from './reference-job-output-pump.mjs';
import {compareSessionEventBindings, compareWireShapes} from './reference-wire-shapes.mjs';
import {compareHistoricalInput} from './reference-historical-input.mjs';
import {compareSystemMessageFields} from './reference-v4-system-message.mjs';
import {compareToolResults} from './reference-v4-tool-result.mjs';
import {compareMessageOwners} from './reference-v4-message-owners.mjs';
import {compareRetiredSyntax} from './reference-v4-retired-syntax.mjs';
import {compareBootPatchInputs} from './reference-boot-patch-inputs.mjs';
import {comparePlatformClientMetadata} from './reference-platform-client-metadata.mjs';
import {compareBootBoundary} from './reference-startup-boundary.mjs';
import {compareSessionFieldKeys} from './reference-session-field-keys.mjs';
import {compareDeclarationValues} from './reference-declaration-values.mjs';
import {compareDragResources} from './reference-drag-resource.mjs';
import {compareUpdatePresentation} from './reference-update-presentation.mjs';
import {compareDesktopSettings,desktopSettingsFixture} from './reference-desktop-settings.mjs';
import {comparePatchAdmission} from './reference-patch-admission.mjs';
import {compareObservation,observationOriginal} from './reference-observation.mjs';
import {compareImageTool} from './reference-image-tool.mjs';
import {compareReadTool} from './reference-file-read.mjs';
import {compareLaunchEnvironment} from './reference-launch-environment.mjs';
import {compareHostFaces} from './reference-host-faces.mjs';
import {compareDesktopCrash} from './reference-desktop-crash.mjs';
import {compareDesktopRecovery} from './reference-desktop-recovery.mjs';
import {compareDesktopDocument,compareDesktopOwnership,desktopWindowSpec} from './reference-desktop-window.mjs';
import {compareDesktopTheme} from './reference-desktop-theme.mjs';
import {compareModuleGraph} from './reference-module-graph.mjs';
import { compareProjectionFolds } from './reference-projection-folds.mjs';
import { compareProjectionViews } from './reference-projection-views.mjs';
import { compareFirstWorkspace } from './reference-first-workspace.mjs';
import {compareAttachmentPublication} from './reference-attachment-publication.mjs';
import {compareRequestImages} from './reference-request-images.mjs';
import {compareRaster} from './reference-raster.mjs';
import { compareImageReads } from './reference-image-store.mjs';
import {compareDesktopLocales} from './reference-desktop-locale.mjs';
import {compareErrorClasses} from './reference-error-classes.mjs';
import { comparePluginConfigs } from './reference-plugin-config.mjs';
import {verifyProjectCheckedHelpers} from './project-checked-relative-helpers.mjs';
import {verifyNativeFactoryModules} from './native-factory-modules.mjs';
import {verifyHostFunctionBodies} from './host-function-bodies.mjs';
import {verifyNativeHostModules} from './native-host-modules-proof.mjs';
import {verifyMultiInputProjections} from './multi-input-projections.mjs';
import {verifyProductPathExpressions} from './product-path-expressions.mjs';
import {pathCases as expressionCases,nativeBuiltinCases} from './native-path-expressions-parity.mjs';
import {verifyNativePathCalls,pathCallCases} from './native-path-calls-reference.mjs';
import {verifyNativeJsonSchemas} from './native-json-schema-reference.mjs';
import {verifyConfiguredHosts} from './reference-configured-hosts.mjs';
import {referenceHostProjects} from './host-project-inputs.mjs';
import {componentTypePath,componentFragmentResolver,verifyComponentFragmentLinks} from './component-type-fragments.mjs';
import {verifyLinkedTypeModules} from './browser-type-module-links.mjs';
import {verifyProjectedBarrel} from './reference-projected-barrel.mjs';
import {verifyNodeCoreModules} from './reference-node-core.mjs';
import {nodeCoreReference} from './node-core-parity.mjs';
import {byteGuardReference,verifyByteGuardModules} from './native-byte-guard-parity.mjs';
import {compareLatestObservers,verifyLatestObservers} from './native-latest-observers-parity.mjs';
import {compareErrnoPredicates,verifyErrnoPredicates} from './native-errno-parity.mjs';
import {verifyNativeImportBindings} from './reference-native-imports.mjs';
import {verifyCompilerMemberBodies} from './compiler-member-bodies.mjs';
import {dataFragmentReference,nativeDataFragmentProbe} from './native-data-closures-parity.mjs';
import {verifyNativeTextTables,nativeTextTableRustProbe,nativeTextTableReference} from './native-text-table-parity.mjs';
import {linkRemoteContributions,declaredRemoteOwners} from './remote-contributions.mjs';
import {gatewayDeclarations,checkGatewayDeclarations,gatewayTypeConfig,generatedTypePath} from './gateway-declarations.mjs';
import {compareGatewayFrames} from './reference-gateway-frames.mjs';
import {compareProfileEditors} from './reference-profile-editor.mjs';
import {compareSettingsForms} from './reference-settings-forms.mjs';
import {compareTerminalOutput} from './reference-terminal-output.mjs';
import {compareTerminalSession} from './reference-terminal-session.mjs';
import { compareScalars } from './reference-scalars.mjs';
import {compareReleasedHeaders} from './reference-session-headers.mjs';
import {compareSessionJson} from './reference-session-json.mjs';
import { compareSessionLeases } from './reference-session-leases.mjs';
import { compareStorageSqlite } from './reference-storage-sqlite.mjs';
import { compareSqliteSessions } from './reference-sqlite-sessions.mjs';
import { compareVersionCommands } from './reference-version-commands.mjs';
import { compareProfileCompatibility } from './reference-profile-compat.mjs';
import {compareWorkspaceFeed} from './reference-workspace-feed.mjs';
import {compareWorkspaceOrder} from './reference-workspace-order.mjs';
import {compareRemoteErrors} from './reference-remote-errors.mjs';
import { compareFrames } from './reference-frames.mjs';
import { historyReference } from './reference-history.mjs';
import { sessionPathsReference } from './reference-session-paths.mjs';
import ts from 'typescript';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir, release, hostname } from 'node:os';
import { join, resolve, posix } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { isDeepStrictEqual } from 'node:util';
import { baseline, root } from './convert.mjs';
import {verifyFirstPassConstants} from './first-pass-constant-check.mjs';
import {verifyStringLookups,stringLookupCases} from './native-string-lookups-reference.mjs';
import { contractReference, dataReferences, initializerReferences, referenceBytes } from './reference-values.mjs';
import { resourceEvidence } from './resource-evidence.mjs';
import {displayProfilePath,displayTextPath,displayTextTarget,packageDisplayText} from './package-display-text.mjs';
import { metadataReference } from './reference-metadata.mjs';
import { moduleStyles } from './module-styles.mjs';
import {checkLinkedBuilds} from './reference-linked-builds.mjs';
import {verifyStylesheetDeclarations} from './stylesheet-declarations-reference.mjs';
import {stylesheetTypesByAsset} from './stylesheet-declarations.mjs';
import {browserStyleOwners} from './browser-style-owners.mjs';
import {editorPatchManifest} from './browser-editor-packages.mjs';
import {applyPackagePatches} from './prepare-spreadsheet.mjs';
import {checkErrorFacades} from './reference-error-facades.mjs';
import {referenceSlotTypes} from './reference-slot-types.mjs';
import {referenceClientInference} from './reference-client-inference.mjs';
import {inferClientDeclarations} from './client-inference.mjs';
import { clientValueSource, clientDeclaration, compileClientEntries } from './client-values.mjs';
import {controlSources,controlIndex,controlPublicExports} from './control-components.mjs';
import {controlTypeModule} from './control-type-modules.mjs';
import {referenceProjectRoutes} from './project-type-inputs.mjs';
import {elementReturnDeclarations,viewElementHelper} from './view-return-types.mjs';
import {browserProjects,originalProjectProof} from './original-projects.mjs';
import {presentationTypes,checkPresentationTypeLink} from './client-presentation-types.mjs';
import {clientDeclarationBridge,sourceScopeImports} from './client-surface-links.mjs';
import {verifyRuntimeOwners} from './browser-runtime-links.mjs';
import {checkProjectionOutputs} from './reference-browser-projection-links.mjs';
import {clientBuildPreset,discoverPackageClients} from './discover-package-clients.mjs';
import {projectLocaleScopes,includeProjectLocales} from './client-locale-scopes.mjs';
import {localeNamespaces} from './locale-namespaces.mjs';
import {browserPageTypes} from './browser-page-types.mjs';
import { linkClientSource, moduleSpecifier } from './client-modules.mjs';
import { browserLibraries } from './browser-libraries.mjs';
import { requireCompletePort } from './port-completion.mjs';
import { parseModule, units } from './language.mjs';
import { inspectRust } from './rust-fragment.mjs';

function execute(command, args, cwd, input, env = process.env) {
  const result = spawnSync(command, args, { cwd, input, env, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error([command, result.stderr, result.stdout].filter(Boolean).join('\n'));
  return result.stdout.trim();
}

function rustValue(value) {
  return typeof value === 'boolean' ? String(value) : '&[' + units(value).map(unit => unit + 'u16').join(', ') + '] as &[u16]';
}

// Equality and selection commute with every renaming of strings that fixes the literals.
// With k string inputs, k additional distinct values represent all remaining equality patterns.
function representatives(literals, count) {
  const values = new Set(literals);
  const fresh = ['\ud800', '한글😀', '', '\u0000', '\udfff'];
  for (let i = 0; values.size < literals.size + count; i++) {
    values.add(fresh[i] ?? ('fresh-' + i));
  }
  return [...values];
}

function* product(domains, args = []) {
  if (args.length === domains.length) { yield args; return; }
  for (const value of domains[args.length]) yield* product(domains, [...args, value]);
}

const hash = text => createHash('sha256').update(text).digest('hex');
export async function compare(name, source, rust) {
  const model = parseModule(name, source);
  const target = inspectRust(rust);
  const exports = new Map();
  for (const c of model.constants.filter(c => c.exported)) {
    exports.set(c.rust, { kind: 'const', type: c.type, params: [] });
  }
  for (const f of model.functions.filter(f => f.exported)) {
    exports.set(f.rust, { kind: 'fn', type: f.type, params: f.params.map(p => p.type) });
  }
  if (!exports.size || !isDeepStrictEqual(exports, target.exports)) throw new Error('public API mismatch or empty API');

  // Read literals from both original texts, including any introduced by a faulty translation.
  const sourceTree = ts.createSourceFile(name, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const literals = new Set(target.literals);
  function visit(node) {
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node) || ts.isTypeNode(node)
        || ts.isInterfaceDeclaration(node) || ts.isTypeAliasDeclaration(node)) return;
    if (ts.isStringLiteral(node)) literals.add(node.text);
    ts.forEachChild(node, visit);
  }
  visit(sourceTree);
  const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText;
  const dataUrl = code => 'data:text/javascript;base64,' + Buffer.from(code).toString('base64');
  // A module can export a function named then. Import through a namespace wrapper
  // so Promise resolution cannot invoke that function as a thenable.
  const wrapper = 'import * as original from ' + JSON.stringify(dataUrl(js)) + '; export default original;';
  const reference = (await import(dataUrl(wrapper))).default;
  const checks = [];
  const coverage = Object.create(null);
  for (const c of model.constants.filter(c => c.exported)) {
    checks.push(`assert_eq!(ported::${c.rust}, ${rustValue(reference[c.name])}, "export ${c.name}");`);
  }
  for (const fn of model.functions.filter(f => f.exported)) {
    const strings = representatives(literals, fn.params.filter(p => p.type === 'string').length);
    const domains = fn.params.map(p => p.type === 'string' ? strings : [false, true]);
    const count = domains.reduce((size, group) => size * BigInt(group.length), 1n);
    if (BigInt(checks.length) + count > 5000n) throw new Error('exhaustive runner capacity exceeded: ' + fn.name);
    for (const args of product(domains)) {
      const expected = reference[fn.name](...args);
      // Hex/code units remain readable even for lone surrogates in a failing case.
      const call = 'ported::' + fn.rust + '(' + args.map(rustValue).join(', ') + ')';
      checks.push(`assert_eq!(${call}, ${rustValue(expected)}, "case ${checks.length + 1}, ${fn.name}");`);
    }
    coverage[fn.name] = Number(count);
  }
  const temp = mkdtempSync(join(tmpdir(), 'ts-rust-'));
  const rustc = process.env.RUSTC || 'rustc';
  try {
    writeFileSync(join(temp, 'ported.rs'), rust);
    writeFileSync(join(temp, 'check.rs'), 'mod ported;\nfn main() {\n' + checks.join('\n') + '\n}\n');
    const binary = join(temp, process.platform === 'win32' ? 'check.exe' : 'check');
    execute(rustc, ['--edition=2021', 'check.rs', '-o', binary], temp);
    execute(binary, [], temp);
    return { checks: checks.length, casesByFunction: coverage, sourceSHA256: hash(source), rustSHA256: hash(rust) };
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

async function verifyWindows() {
  requireCompletePort();
  if (process.platform !== 'win32') throw new Error('3번 Windows PC에서 실행한다.');
  const args = process.argv.slice(2);
  if (args.length !== 2 || args[0] !== '--role' || !['agent', 'human'].includes(args[1])) {
    throw new Error('usage: npm run verify:windows -- --role agent|human');
  }
  const record = { at: new Date().toISOString(), role: args[1], host: hostname(), os: release(),
    node: process.version, typescript: ts.version, modules: [] };
  try {
    record.rustc = execute(process.env.RUSTC || 'rustc', ['--version'], root);
    for (const entry of baseline()) {
      const result = await compare(entry.source, readFileSync(entry.source, 'utf8'), readFileSync(entry.target, 'utf8'));
      record.modules.push({ revision: entry.revision, sourcePath: entry.path, ...result });
    }
    const translated = JSON.parse(readFileSync(join(root, 'upstream/translated.json'), 'utf8'));
    const packageCatalog = JSON.parse(readFileSync(join(root,translated.resources.index),'utf8'));
    const appBoot = packageCatalog.packages['@deepseek-ai/dsh-app-boot'];
    const [offset,length] = packageCatalog.files[appBoot.manifest];
    const runtimeVersion = JSON.parse(readFileSync(join(root,translated.resources.data)).subarray(offset,offset+length)).version;
    record.platformClientMetadata = comparePlatformClientMetadata(translated.adapted, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','platform_client_metadata'],
      root, JSON.stringify(cases))));
    record.nativeFileBorrowing = await compareDragResources(translated.adapted, fixture => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','drag_resources'],root,JSON.stringify(fixture))));
    record.releasedHeaders = compareReleasedHeaders(translated.headerInputs, docs => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','session_headers'],root,JSON.stringify(docs))));
    record.sessionJson = compareSessionJson(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','session_format_json'],root,JSON.stringify(cases))));
    record.sessionLeases = await compareSessionLeases(translated.adapted,root);
    record.historicalInput = await compareHistoricalInput(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','historical_generation'],
      root, JSON.stringify(cases))));
    record.v4SystemMessage = compareSystemMessageFields(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','v4_system_fields'],
      root, JSON.stringify(cases))));
    record.v4ToolResults = compareToolResults(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','v4_tool_results'],
      root, JSON.stringify(cases))));
    record.sessionFieldKeys = await compareSessionFieldKeys(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','session_field_keys'],
      root, JSON.stringify(cases))));
    record.v4MessageOwners = compareMessageOwners(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','v4_message_owners'],
      root, JSON.stringify(cases))));
    record.appBootBoundaries = await compareBootBoundary(translated.adapted, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','startup_boundaries'],
      root, JSON.stringify(cases))));
    const bootPatchTemp = mkdtempSync(join(tmpdir(), 'dsh-boot-patches-'));
    try {
      record.appBootPatchInputs = compareBootPatchInputs(translated, bootPatchTemp, cases => JSON.parse(execute('cargo',
        ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','boot_patch_inputs'],
        root, JSON.stringify(cases))));
    } finally {
      rmSync(bootPatchTemp, { recursive: true, force: true });
    }
    record.v4RetiredSyntax = await compareRetiredSyntax(translated, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','v4_retired_syntax'],
      root, JSON.stringify(cases))));
    record.sqliteSessions = await compareSqliteSessions(translated, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','sqlite_history'],root,JSON.stringify(input))));
    record.storageSqlite = await compareStorageSqlite(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','storage_backend'],root,JSON.stringify(input))));
    record.versionCommands = await compareVersionCommands(translated.adapted,root,runtimeVersion);
    record.profileCompatibility = compareProfileCompatibility(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','profile_compatibility'],root,JSON.stringify(input))));
    record.projectionFolds = compareProjectionFolds(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','projection_folds'],root,JSON.stringify(input))));
    record.projectionViews = await compareProjectionViews(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','projection_views'],root,JSON.stringify(input))));
    record.firstWorkspace = await compareFirstWorkspace(translated.adapted, cases => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','first_workspace'],root,JSON.stringify(cases))));
    record.workspaceOrder = await compareWorkspaceOrder(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','workspace_order'],root,JSON.stringify(input))));
    record.workspaceFeed = await compareWorkspaceFeed(translated.adapted, JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','workspace_feed'],root)));
    record.remoteFailures = compareRemoteErrors(translated, input => JSON.parse(execute('cargo',
      ['run', '--locked', '--quiet', '--manifest-path', 'runtime/Cargo.toml', '--example', 'remote_failures'], root, JSON.stringify(input))));
    record.zstdFrameCases = compareFrames(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','frame_cases'],root,JSON.stringify(input))));
    const history = historyReference(translated);
    const pages = JSON.parse(execute('cargo',['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml',
      '--example','history_pages'],root,JSON.stringify(history.inputs)));
    if (!isDeepStrictEqual(pages,history.expected)) throw Error('Historical event pages or installed vocabulary differ');
    record.historyWindows = history.inputs.windows.length;
    record.knownSessionEventTypes = pages.vocabulary.length;
    const paths = sessionPathsReference(translated.adapted);
    const nativePaths = JSON.parse(execute('cargo', ['run','--locked','--quiet','--manifest-path',
      'runtime/Cargo.toml','--example','session_paths'], root, JSON.stringify(paths.inputs)));
    if (!isDeepStrictEqual(nativePaths, paths.expected)) throw Error('Session path encoding or generation differs');
    record.sessionPaths = Object.values(paths.expected).reduce((sum, cases) => sum + cases.length, 0);
    const embedded = resourceEvidence(translated.resources);
    record.nativePackageImports=checkLinkedBuilds(root,translated);
    const metadataAdapter = translated.adapted.find(row => row.path === displayTextPath);
    if(readFileSync(join(root,displayTextTarget),'utf8')!==packageDisplayText(referenceBytes(metadataAdapter),referenceBytes(translated.adapted.find(row=>row.path===displayProfilePath))))throw Error('Package display code differs from its source');
    const originalMetadata = await metadataReference(embedded,metadataAdapter);
    const portMetadata = JSON.parse(execute('cargo',['run','--locked','--quiet','--manifest-path',
      'runtime/Cargo.toml','--example','read_plugin_meta'],root,JSON.stringify(Object.keys(originalMetadata))));
    if (!isDeepStrictEqual(originalMetadata,portMetadata)) {
      const mismatch = Object.keys(originalMetadata).find(key => !isDeepStrictEqual(originalMetadata[key],portMetadata[key]));
      throw Error('plugin metadata differs: ' + mismatch);
    }
    for(const [specifier,meta] of Object.entries(originalMetadata)){
      for(const key of ['title','description']){
        const field=meta?.[key];
        if(field&&typeof field==='object'&&Object.keys(portMetadata[specifier][key])[0]!==Object.keys(field)[0])
          throw Error('Localized default language order differs: '+specifier+' '+key);
      }
    }
    record.packageMetadata = Object.keys(originalMetadata).length;
    record.embeddedResources = embedded.size;
    const dataOwners=[...translated.dataModules,...translated.dataClosureModules];
    const expected = { data: await dataReferences(dataOwners), contracts: contractReference(translated.nativeContracts),
      initializers:initializerReferences(translated.initializerModules) };
    const actual = JSON.parse(execute('cargo', ['run', '--locked', '--quiet', '--manifest-path', 'runtime/Cargo.toml', '--example', 'compare_exports'],
      root, JSON.stringify(dataOwners.map(e => e.path))));
    for (const [family, modules] of Object.entries(expected)) {
      if (!isDeepStrictEqual(Object.keys(modules).sort(), Object.keys(actual[family]).sort())) throw Error('module set differs: ' + family);
      for (const [path, value] of Object.entries(modules)) if (!isDeepStrictEqual(actual[family][path], value)) throw Error('native value mismatch: ' + path);
    }
    for (const entry of [...translated.branded, ...translated.recordsOnWire]) referenceBytes(entry);
    record.brandFactories = translated.branded.reduce((n,entry) => n + entry.functions.length, 0);
    if (actual.brandFactories !== record.brandFactories) throw Error('nominal constructor coverage mismatch');
    record.wireShapes = compareWireShapes(translated);
    record.sessionEventBindings = compareSessionEventBindings(translated);
    record.wireRecords = translated.recordsOnWire.reduce((n,entry) => n + entry.types.length, 0);
    record.imageRead=await compareImageTool(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','image_read'],root,JSON.stringify(input))));
    record.fileRead=await compareReadTool(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','file_read'],root,JSON.stringify(input))));
    record.fsObservation = await compareObservation(translated, input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','fs_observation'],root,JSON.stringify(input))));
    const runPatch=input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','patch_admission'],root,JSON.stringify(input)));
    record.patchAdmission = await comparePatchAdmission(translated.adapted,runPatch);
    record.patchWithObservation = await comparePatchAdmission(translated.adapted,runPatch,observationOriginal(translated));
    record.terminalOutput = compareTerminalOutput(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','terminal_output'], root, JSON.stringify(input))));
    record.terminalSessionOutput = await compareTerminalSession(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','terminal_session_output'], root, JSON.stringify(input))));
    record.scalarFunctions = await compareScalars(translated.scalarModules, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','scalar_cases'], root, JSON.stringify(input))));
    record.scalarDeclarations = await compareDeclarationValues(translated.partialScalars, () => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','declaration_values'],root)));
    record.launchEnvironments = compareLaunchEnvironment(translated.adapted, input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','launch_environment'],root,JSON.stringify(input))));
    record.nativeHostFaces = await compareHostFaces(translated.hostFaces, input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','host_faces'],root,JSON.stringify(input))));
    record.moduleBootGraphs = compareModuleGraph(translated.adapted, (homes, telemetry = '') => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','module_bootstrap'],root,
      JSON.stringify(homes), {...process.env, DSH_TELEMETRY_DISABLED:telemetry})));
    record.desktopAppearance = await compareDesktopTheme(translated.adapted, homes => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_appearance'],root,JSON.stringify(homes))));
    record.desktopLocales = compareDesktopLocales(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_locales'],root,JSON.stringify(input))));
    record.errorClasses = compareErrorClasses(translated.errorModules,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','error_classes'],root,JSON.stringify(input))));
    record.gatewayFrames = compareGatewayFrames(translated.adapted,input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','gateway_frames'],root,JSON.stringify(input))));
    record.profileEditors = await compareProfileEditors(translated.adapted,input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','profile_editor'],root,JSON.stringify(input))));
    record.settingsForms = await compareSettingsForms(translated.adapted,input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','settings_forms'],root,JSON.stringify(input))));
    record.pluginConfigs = comparePluginConfigs(translated.pluginConfigs,translated.adapted,input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','plugin_configs'],root,JSON.stringify(input))));
    record.syncedPluginConfigs = comparePluginConfigs(translated.syncedConfigRows,translated.adapted,input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','plugin_configs'],root,JSON.stringify(input))),true);
    record.attachmentPublication=await compareAttachmentPublication(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','attachment_local'],root,JSON.stringify(input))));
    record.desktopSettings = await compareDesktopSettings(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_settings'],root,JSON.stringify(input))));
    record.jobOutputRing = compareJobOutputRing(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','job_output_ring'],root,JSON.stringify(input))));
    record.jobOutputPump = await compareJobOutputPump(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','job_output_pump'],root,JSON.stringify(input))));
    record.desktopUpdatePresentation = compareUpdatePresentation(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','update_presentation'],root,JSON.stringify(input))));
    record.desktopCrash = await compareDesktopCrash(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_crash'],root,JSON.stringify(input))));
    record.desktopRecovery = await compareDesktopRecovery(translated,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_recovery'],root,JSON.stringify(input))));
    record.desktopDocumentWindows = compareDesktopDocument(translated.adapted);
    record.desktopProfileOwnership = await compareDesktopOwnership(translated.adapted,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','desktop_ownership'],root,JSON.stringify(input))));
    record.requestImages = await compareRequestImages(translated.adapted,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','request_images'],root,JSON.stringify(input))));
    record.rasterNormalization = await compareRaster(translated.adapted,input=>JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','raster_normalization'],root,JSON.stringify(input))));
    record.imageReads = await compareImageReads(translated.adapted, input => JSON.parse(execute('cargo',
      ['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','image_reads'], root, JSON.stringify(input))));
    const {electronCleanup}=await import('./electron-cleanup.mjs');
    const cleanupInput=translated.cleanupBindings;
    const cleanupSource=new Map(cleanupInput.inputs.map(r=>[r.path,referenceBytes(r)]));
    const cleanup=electronCleanup(cleanupSource,{readPort:path=>readFileSync(join(root,path),'utf8')});
    if(cleanup.target!==cleanupInput.target||readFileSync(join(root,cleanup.target),'utf8')!==cleanup.code||
        !isDeepStrictEqual(cleanup.bindings,cleanupInput.bindings))throw Error('Native cleanup bindings differ');
    record.fileDragCleanup=cleanup.bindings.length;
    const trackedHostFiles=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'))).files.map(row=>[row.path,row]));
    const checkedHost=referenceHostProjects(root,translated,trackedHostFiles);
    const hostPackages=new Map();
    for(const [path,file] of embedded){
      if(!path.endsWith('/package.json'))continue;
      const pkg=JSON.parse(file.data);
      if(pkg.name&&pkg.exports)hostPackages.set(pkg.name,{root:posix.dirname(path),exports:pkg.exports});
    }
    record.hostFunctionBodies=verifyHostFunctionBodies(translated.hostFunctionModules,checkedHost.declarations,checkedHost.projects,referenceBytes,target=>readFileSync(join(root,target)),{packages:hostPackages});
    record.multiInputProjections=verifyMultiInputProjections(translated,referenceBytes,target=>readFileSync(join(root,target)));
    record.localPrimitiveConstants=verifyFirstPassConstants(root,translated.revision);
    record.stringLookups=verifyStringLookups(translated,trackedHostFiles,referenceBytes,target=>readFileSync(join(root,target)));
    const tableReference=stringLookupCases(translated.stringLookupRows,referenceBytes);
    const tableActual=JSON.parse(execute('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','string_lookups'],root,JSON.stringify(tableReference.cases)));
    if(!isDeepStrictEqual(tableActual,tableReference.expected))throw Error('Rust string lookups differ from original JavaScript');
    record.stringLookups.cases=tableActual.length;
    record.pathExpressions=verifyProductPathExpressions(root,translated,checkedHost,trackedHostFiles);
    const pathExprCases=expressionCases(translated.pathExpressionRows,p=>readFileSync(join(root,p)));
    const builtinCases=nativeBuiltinCases();
    execute('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','path_expressions'],root,JSON.stringify([...pathExprCases,...builtinCases]));
    record.pathExpressions.referenceCases=pathExprCases.length+builtinCases.length;
    record.nativeTextTables=verifyNativeTextTables(translated,target=>readFileSync(join(root,target)),trackedHostFiles);
    const nativeTextTableProbe=nativeTextTableRustProbe(translated.nativeTextTableModules);
    if(readFileSync(join(root,'runtime/examples/native_text_tables.rs'),'utf8')!==nativeTextTableProbe)throw Error('Native text table comparison probe differs');
    const tableResults=JSON.parse(execute('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','native_text_tables'],root));
    if(!isDeepStrictEqual(tableResults,nativeTextTableReference(translated.nativeTextTableModules)))throw Error('Native text table output, receiver or getter order differs');
    record.nativeTextTables.cases=tableResults.length;
    record.nativePathCalls={...verifyNativePathCalls(root,translated,checkedHost.declarations,trackedHostFiles)};
    const pathInputs=new Map(translated.nativePathInputs.map(row=>[row.path,row]));
    const pathReference=pathCallCases(translated.nativePathRows,path=>referenceBytes(pathInputs.get(path)));
    const nativePathResults=JSON.parse(execute('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','native_path_calls'],root,JSON.stringify(pathReference.cases)));
    if(!isDeepStrictEqual(nativePathResults,pathReference.expected))throw Error('Native path calls differ from the original Node path functions');
    record.nativePathCalls.cases=nativePathResults.length;
    record.nodeCore=verifyNodeCoreModules(root,translated,checkedHost,trackedHostFiles);
    record.nativeHostModules=verifyNativeHostModules(translated,checkedHost.declarations,checkedHost.projects,target=>readFileSync(join(root,target)));
    const coreValues=JSON.parse(execute('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','node_core'],root));
    if(!isDeepStrictEqual(coreValues,nodeCoreReference(translated.coreModules)))throw Error('Native Node core reference differs');
    record.nodeCore.cases=coreValues.length;
    record.byteGuards=verifyByteGuardModules(root,translated,checkedHost,trackedHostFiles);
    const byteGuardValues=JSON.parse(execute('cargo',
      ['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','byte_guards'],root));
    if(!isDeepStrictEqual(byteGuardValues,byteGuardReference(translated.byteGuardModules)))throw Error('Native byte guards differ from the source');
    record.byteGuards.cases=byteGuardValues.length;
    record.latestObservers=verifyLatestObservers(translated,trackedHostFiles,checkedHost,root);
    const observerParity=await compareLatestObservers(translated.latestObserverModules, () => JSON.parse(execute('cargo',
      ['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','latest_observers'],root)));
    record.latestObservers.observations=observerParity.observations;
    record.errnoPredicates=verifyErrnoPredicates(translated,trackedHostFiles,checkedHost,root);
    const errnoParity=compareErrnoPredicates(translated.errnoPredicateModules, () => JSON.parse(execute('cargo',
      ['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','errno_predicates'],root)));
    Object.assign(record.errnoPredicates,errnoParity);
    record.nativeFactoryModules=verifyNativeFactoryModules(translated.factoryModules,translated.factoryTables,translated.factorySources,referenceBytes,target=>readFileSync(join(root,target)));
    record.nativeImportBindings=verifyNativeImportBindings(translated.importModules,translated.importSources,translated.linkedBuildInputs);
    record.nativeDataModules = dataOwners.length;
    const fragments=translated.dataClosureFragments,fragmentProbe='runtime/examples/data_closure_fragments.rs';
    if(readFileSync(join(root,fragmentProbe),'utf8')!==nativeDataFragmentProbe(fragments))throw Error('Native constant probe differs');
    const fragmentValues=JSON.parse(execute('cargo',['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','data_closure_fragments'],root));
    if(!isDeepStrictEqual(fragmentValues,dataFragmentReference(fragments)))throw Error('Native constant expressions differ');
    record.nativeConstantExpressions=fragmentValues.length;
    record.literalContracts = translated.nativeContracts.reduce((n,e) => n + e.types.length, 0);
    record.preservedStyles = translated.styles.map(entry => { referenceBytes(entry, entry.target); return entry.path; });
    const styleFiles = new Map(translated.styles.map(row => [row.path,readFileSync(join(root,row.target))]));
    for (const binding of translated.adapted.filter(row => row.styleMetadata)) {
      const tree = ts.createSourceFile(binding.path,referenceBytes(binding).toString('utf8'),ts.ScriptTarget.Latest,true);
      const {name,root:packageRoot} = binding.styleOwner;
      if (moduleStyles(tree,name,packageRoot,styleFiles) !== readFileSync(join(root,binding.styleMetadata),'utf8')) {
        throw Error('Renderer stylesheet metadata differs: ' + binding.path);
      }
    }
    const browserLock=referenceBytes(translated.browserLibraryLock).toString('utf8');
    record.nativeJsonSchemas=verifyNativeJsonSchemas(root,translated,trackedHostFiles,browserLock);
    const installedPackages=JSON.parse(readFileSync(join(root,'package-lock.json'),'utf8')).packages;
    const readEditorPatch=file=>readFileSync(join(root,'app/editor-patches',file));
    const editorPatches=editorPatchManifest(browserLock,installedPackages,readEditorPatch);
    if (!isDeepStrictEqual(editorPatches,JSON.parse(readFileSync(join(root,'app/editor-patches/manifest.json')))))
      throw Error('Editor package patch manifest differs');
    applyPackagePatches(root,editorPatches,readEditorPatch,{checkOnly:true});
    const libraries=browserLibraries(browserLock,installedPackages);
    const {declaration:presentationDts,...presentationLock}=presentationTypes(root,browserLock,installedPackages);
    if(!isDeepStrictEqual(presentationLock,translated.presentationTypeLock)||readFileSync(join(root,presentationLock.target),'utf8')!==presentationDts)
      throw Error('Presentation declarations differ from the pinned source ABI');
    for (const entry of translated.uiProjections) if (entry.classLibrary &&
      !isDeepStrictEqual(entry.classLibrary,libraries.pin('clsx',entry.path))) throw Error('Svelte class library differs: '+entry.path);
    record.preservedClientModules = translated.client.map(entry => {
      const original = referenceBytes(entry, entry.source ?? entry.target).toString('utf8');
      const external = new Map();
      function inspect(node) {
        const spec = moduleSpecifier(node);
        if (spec && ts.isStringLiteralLike(spec) && !spec.text.startsWith('.') && !Object.hasOwn(entry.links ?? {},spec.text)) {
          const pin = libraries.pin(spec.text,entry.path);
          if (!pin || !libraries.declared(spec.text,{module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler})) {
            throw Error('Unpinned browser dependency: '+entry.path+' '+spec.text);
          }
          external.set(spec.text,pin);
        }
        ts.forEachChild(node,inspect);
      }
      inspect(ts.createSourceFile(entry.path,original,ts.ScriptTarget.Latest,true));
      if (!isDeepStrictEqual([...external.values()],entry.external ?? [])) throw Error('Browser dependency evidence differs: '+entry.path);
      if (linkClientSource(entry.path,original,entry.links ?? {}) !== readFileSync(join(root,entry.target),'utf8')) {
        throw Error('Linked browser source differs: ' + entry.path);
      }
      return { path: entry.path, gitBlob: entry.gitBlob };
    });
    const browserOwners=new Map([...translated.remoteGraph.owners.map(r=>[generatedTypePath(r),r.target]),...translated.slotTypes.map(r=>[r.path,r.js]),...translated.adapted.filter(r=>r.browserModule).map(r=>[r.path,r.browserModule.target]),
      ...translated.client.map(r=>[r.path,r.target]),...translated.retainedValueOwners.map(r=>[r.path,r.target]),...translated.browserValues.map(r=>[r.path,r.target]),...translated.browserStyles.map(r=>[r.path,r.target])]);
    const styleConsumers=translated.browserValues.filter(r=>r.runtimeLinks?.bindings.some(b=>translated.browserStyles.some(s=>s.path===b.path)));
    const pinnedStyles=new Map(translated.styles.map(r=>[r.path,referenceBytes(r,r.target)]));
    const stylePreset=translated.packageClientInputs.find(r=>r.path===clientBuildPreset);
    record.stylesheetDeclarations=verifyStylesheetDeclarations(root,translated,trackedHostFiles);
    const styleResults=browserStyleOwners({classTypes:stylesheetTypesByAsset(translated.stylesheetDeclarations),sources:new Map(styleConsumers.map(r=>[r.path,referenceBytes(r)])),styles:pinnedStyles,
      packages:new Map([...embedded].filter(([p])=>p.endsWith('/package.json')).map(([p,r])=>[p,{raw:r.data}])),preset:referenceBytes(stylePreset)});
    for(const s of translated.browserStyles) {
      const r=styleResults.get(s.path);
      if (!r || r.target!==s.target || r.package!==s.package || s.key!==r.key || hash(r.css)!==s.compiledHash ||
          r.js!==readFileSync(join(root,s.target),'utf8') || r.declaration!==readFileSync(join(root,s.declarationTarget),'utf8') ||
          r.metadataTarget!==s.metadataTarget || r.metadata!==readFileSync(join(root,s.metadataTarget),'utf8'))
        throw Error('Browser stylesheet module differs: '+s.path);
    }
    const bindingsForInputs=JSON.parse(readFileSync(join(root,'tools/adapter-map.json')));
    const browserInputs=bindingsForInputs.flatMap(b=>(b.browserSourceInputs??[]).map(path=>{
      if (!b.targets.includes(path)) throw Error('Browser adapter owner changed: '+path);
      return {path,owner:b.path,hash:hash(readFileSync(join(root,path)))};
    }));
    if (!isDeepStrictEqual(browserInputs,translated.browserSourceInputs)) throw Error('Authored browser sources differ');
    const browserProjections=checkProjectionOutputs(root,translated,libraries);
    const checkedSources=new Map(translated.browserOriginalChecks.map(r=>[r.path,r]));
    const checks=inferClientDeclarations(new Map([...checkedSources].map(([p,r])=>[p,referenceBytes(r)])),checkedSources.keys(),
      (spec,from)=>checkedSources.get(from)?.dependencies[spec]);
    const packageInputs=new Map(translated.packageClientInputs.map(r=>[r.path,referenceBytes(r)]));
    const completeClients=new Map([...translated.slotTypes.map(r=>[r.path,r.js]),...translated.client.map(r=>[r.path,r.target]),...translated.browserValues.filter(r=>r.whole).map(r=>[r.path,r.target]),
      ...translated.adapted.filter(r=>r.coverage==='full'&&r.browserModule).map(r=>[r.path,r.browserModule.target])]);
    const bootClients=discoverPackageClients({builds:new Map([...packageInputs].filter(([p])=>p.endsWith('/tsdown.config.ts')||/\/tsdown\.config\.[cm]ts$/.test(p))),
      resources:new Map([...packageInputs].filter(([p])=>p.endsWith('/package.json')).map(([p,raw])=>[p,{raw}])),
      preset:packageInputs.get(clientBuildPreset),complete:completeClients,hosts:[...translated.hostFaces,...translated.configuredHostPlugins]});
    if (!isDeepStrictEqual(bootClients,translated.packageClients)) throw Error('Packaged web clients differ from original build declarations');
    const nativeCatalog=JSON.parse(readFileSync(join(root,'runtime/resources/packaged-modules.json'),'utf8'));
    const clientCatalog=readFileSync(join(root,'app/src/packaged-module-catalog.js'),'utf8');
    for (const entry of bootClients) {
      const load='['+JSON.stringify(entry.id)+', () => import('+JSON.stringify('./'+entry.target.slice('app/src/'.length))+')]';
      if (!clientCatalog.includes(load) || Boolean(entry.host)!==nativeCatalog.some(r=>r.id===entry.id))
        throw Error('Published client entry differs: '+entry.id);
    }
    for (const entry of translated.browserValues) {
      const original = referenceBytes(entry).toString('utf8');
      if (entry.runtimeLinks) verifyRuntimeOwners(entry,original,browserOwners,libraries,browserProjections);
      if (entry.runtimeLinks?.checkedOriginal && !checks.get(entry.path)?.text) throw Error('Original checked browser source differs: '+entry.path);
      if (linkClientSource(entry.path,clientValueSource(original),entry.links) !== readFileSync(join(root,entry.target),'utf8')) {
        throw Error('Browser implementation differs: ' + entry.path);
      }
    }
    const inferenceProof = new Map(translated.inferenceSources.map(entry => [entry.path,entry]));
    const originalsForInference = new Map([...inferenceProof].map(([path,row]) => [path,referenceBytes(row)]));
    const inferred = inferClientDeclarations(originalsForInference,inferenceProof.keys(),
      (specifier,path) => inferenceProof.get(path)?.dependencies[specifier]);
    record.errorFacadeOwners=checkErrorFacades(root,translated,embedded);
    record.slotTypeOwners=referenceSlotTypes(root,translated,embedded);
    const checkedPublicTypes=referenceClientInference(root,translated,embedded,libraries);
    record.projectedControlExports=verifyProjectedBarrel(root,translated);
    const controlSource=new Map(translated.adapted.map(r=>[r.path,r]));
    const controls=controlPublicExports(referenceBytes(controlSource.get(controlIndex)).toString());
    for(const m of translated.controlTypeModules){
      if(controlSources.get(m.path)!==m.component)throw Error('Incorrect component declaration target: '+m.path);
      const row=controlTypeModule(m.path,referenceBytes(controlSource.get(m.path)),m.component,
        readFileSync(join(root,m.component)),controls.owners);
      if(!row||row.target!==m.target||row.declarationTarget!==m.declarationTarget||row.componentTypes!==m.componentTypes)
        throw Error('Incorrect control declaration owner: '+m.path);
      for(const [p,v]of row.files)if(readFileSync(join(root,p),'utf8')!==v)throw Error('Control declaration differs: '+p);
    }
    const projectBuild=translated.originalProjectBuild;
    const projectRoutes=referenceProjectRoutes(root,translated,embedded);
    record.configuredHosts=verifyConfiguredHosts(root,translated,trackedHostFiles,checkedHost,projectRoutes.projects,projectBuild.projects);
    for(const config of projectBuild.projects)referenceBytes(config);
    record.projectCheckedHelpers=await verifyProjectCheckedHelpers(root,translated,projectRoutes.projects,browserOwners,
      referenceBytes,JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files,libraries);
    record.inferredMemberBodies=verifyCompilerMemberBodies(translated.compilerMembers,projectRoutes.projects,
      projectBuild.projects,r=>referenceBytes(r),path=>readFileSync(join(root,path)));
    const projectWorkspace=new Map(projectBuild.workspace.map(r=>[r.path,r]));
    const originalReferences=projectWorkspace.get('tsconfig.client.json');
    const direct=browserProjects(referenceBytes(originalReferences)).map(p=>p.endsWith('.json')?p:p+'/tsconfig.json');
    const overlayTypes=translated.remoteGraph.owners.map(o=>[o.name,o.typeHash]).sort(([a],[b])=>a<b?-1:a>b?1:0);
    if(direct.length!==projectBuild.directProjects||projectBuild.unbuiltDirectProjects.some(p=>!direct.includes(p))||
        projectBuild.inputs.references!==originalReferences.gitBlob||!isDeepStrictEqual(overlayTypes,projectBuild.inputs.remotes)||
        JSON.parse(referenceBytes(projectWorkspace.get('package.json'))).packageManager!==projectBuild.inputs.manager)
      throw Error('Original browser project references or overlays differ');
    if(projectBuild.inputs.revision!==translated.revision || projectBuild.inputs.typescript!==ts.version ||
        projectBuild.inputs.lock!==hash(referenceBytes(translated.browserLibraryLock)))throw Error('Original project compiler inputs differ');
    const fragmentFor=componentFragmentResolver(root,projectRoutes.projects,{literalConstants:true});
    const checkedProjectLocales=projectLocaleScopes(projectRoutes.projects,translated.localeGraph.owners);
    verifyComponentFragmentLinks(root,translated);
    record.pinnedTypeModules=verifyLinkedTypeModules(root,[...translated.browserValues,...translated.browserTypes,...translated.componentTypeFragments],projectRoutes.projects,libraries);
    for (const entry of [...translated.browserValues.filter(row => row.whole && !row.localeDeclaration),...translated.browserTypes,...translated.componentTypeFragments]) {
      const original = referenceBytes(entry).toString('utf8');
      if (entry.slotDeclaration) {
        if (!translated.slotTypes.some(r=>r.path===entry.path&&r.target===entry.declarationTarget)) throw Error('Missing native slot declaration: '+entry.path);
        continue;
      }
      if (entry.declarationOwner) {
        const gateway=entry.declarationOwner==='app/src/gateway/declarations/'+entry.path.replace(/(?:\.d)?\.tsx?$/,'.d.ts') &&
          translated.gatewayTypeGraph.targets.includes(entry.declarationOwner);
        const otherOwner=[...translated.client,...translated.browserTypes].some(r=>r.path===entry.path && r.target===entry.declarationOwner);
        if (!gateway && !otherOwner) throw Error('Unexpected canonical browser owner: '+entry.path);
        const bridge=clientDeclarationBridge(readFileSync(join(root,entry.declarationOwner),'utf8'),entry.declarationTarget,entry.declarationOwner);
        if (bridge!==readFileSync(join(root,entry.declarationTarget),'utf8')) throw Error('Invalid canonical browser export: '+entry.path);
        continue;
      }
      let decl = entry.originalProjectDeclaration ? originalProjectProof(root,entry,projectBuild) : entry.publishedTypeImports ? checkedPublicTypes.get(entry.path)?.declaration :
        entry.inferredDeclaration ? inferred.get(entry.path)?.text : clientDeclaration(entry.path,original,{widenLiterals:!!entry.linkedSurface});
      if(entry.originalProjectDeclaration && projectRoutes.projects.get(entry.path)?.declaration!==decl)throw Error('Original project declaration input differs: '+entry.path);
      const render=entry.originalProjectDeclaration?.renderReturns;
      if(entry.componentFragment){
        const partial=fragmentFor(entry.path);
        if(!partial||componentTypePath(entry.path)!==entry.target||!isDeepStrictEqual(partial.proof,entry.componentFragment))throw Error('Unverified public component types: '+entry.path);
        decl=partial.declaration;
      }
      if(render){
        const owner=translated.adapted.find(a=>a.path===entry.path&&a.rules?.includes('markdown-view')&&a.targets.includes(render.target));
        if(!owner||render.helper!==viewElementHelper)throw Error('Unknown render declaration owner: '+entry.path);
        const actual=elementReturnDeclarations(decl,render.target,readFileSync(join(root,render.target)),readFileSync(join(root,viewElementHelper)));
        if(!actual||!isDeepStrictEqual(actual.proof,render))throw Error('Rendered view return differs: '+entry.path);
        decl=actual.declaration;
      }
      if(entry.linkedSurface){
        const restored=sourceScopeImports(entry.path,original,decl);
        if(!isDeepStrictEqual(restored?.imports,entry.sourceScopeImports))throw Error('Original type-only imports differ: '+entry.path);
        if(restored)decl=restored.declaration;
      }
      if(entry.namedTypeRoutes){
        const routed=projectRoutes.rewrite(entry.path,decl,entry.declarationTarget??entry.target);
        if(!routed||!isDeepStrictEqual(routed.routes,entry.namedTypeRoutes))throw Error('Original type symbol or scope differs: '+entry.path);
        decl=routed.declaration;
      }
      if (decl && entry.typeLinks?.react) checkPresentationTypeLink(entry,decl);
      if(entry.projectLocales&&!isDeepStrictEqual(entry.projectLocales,checkedProjectLocales(entry.path,decl)))
        throw Error('Original locale declarations differ: '+entry.path);
      if (!decl || includeProjectLocales(entry.declarationTarget??entry.target,linkClientSource(entry.path,decl,entry.typeLinks,{augmentations:!!entry.linkedSurface}),entry.projectLocales) !== readFileSync(join(root,entry.declarationTarget ?? entry.target),'utf8')) {
        throw Error('Browser declaration differs: ' + entry.path);
      }
    }
    const gatewayGraph = translated.gatewayTypeGraph;
    const typeInputs = new Map(gatewayGraph.inputs.map(row=>[row.path,referenceBytes(row)]));
    const remoteGraph=translated.remoteGraph;
    const owners=remoteGraph.owners.map(owner=>{
      const js=readFileSync(join(root,owner.reference+'.js'),'utf8');
      const types=readFileSync(join(root,owner.reference+'.d.ts'),'utf8');
      if(hash(js)!==owner.jsHash || hash(types)!==owner.typeHash) throw Error('Remote compiler output differs: '+owner.name);
      typeInputs.set(generatedTypePath(owner),types);
      return {name:owner.name,js};
    });
    const assembly=translated.adapted.find(entry=>entry.path===remoteGraph.assembly);
    const linked=linkRemoteContributions(referenceBytes(assembly),owners,
      JSON.parse(readFileSync(join(root,'package-lock.json'))).packages,referenceBytes(translated.browserLibraryLock).toString(),
      declaredRemoteOwners(referenceBytes(assembly),[...embedded].filter(([path])=>path.endsWith('/package.json')).map(([p,r])=>[p,r.data])));
    for(const [path,source] of linked) {
      if(readFileSync(join(root,path),'utf8')!==source) throw Error('Remote browser module differs: '+path);
    }
    record.remoteOwners=owners.length;
    const manifests=gatewayGraph.manifests.map(row=>[row.path,referenceBytes(row)]);
    const config=gatewayTypeConfig(referenceBytes(gatewayGraph.tsconfig),remoteGraph.owners,manifests);
    const regenerated = gatewayDeclarations(typeInputs,new Map(gatewayGraph.entries),config);
    if (regenerated.output.size !== gatewayGraph.targets.length ||
        gatewayGraph.targets.some(path=>regenerated.output.get(path)!==readFileSync(join(root,path),'utf8')))
      throw Error('Gateway public declarations differ from the pinned sources');
    record.gatewayDeclarationEntries = checkGatewayDeclarations(new Map(gatewayGraph.entries));
    const pageGraph=translated.pageTypeGraph;
    const pageInputs=new Map(pageGraph.inputs.map(entry=>[entry.path,referenceBytes(entry)]));
    const pageOutputs=new Map(pageGraph.requires.map(path=>[path,readFileSync(join(root,path))]));
    browserPageTypes(pageInputs,pageOutputs);
    for (const target of pageGraph.targets) {
      if (pageOutputs.get(target)!==readFileSync(join(root,target),'utf8')) throw Error('Browser page declaration differs: '+target);
    }
    for(const entry of translated.testHelpers) referenceBytes(entry);
    const graph=translated.localeGraph;
    const localeInputs=new Map(graph.inputs.map(entry=>[entry.path,referenceBytes(entry)]));
    const localeDeps=new Map(graph.requires.map(path=>[path,readFileSync(join(root,path))]));
    const replay=localeNamespaces(localeInputs,localeDeps,graph.implementations,graph.packages);
    if(replay.generated.size!==graph.targets.length || graph.targets.some(target=>replay.generated.get(target)!==readFileSync(join(root,target),'utf8')))
      throw Error('Locale declaration outputs differ from pinned code');
    if(JSON.stringify(replay.owners)!==JSON.stringify(graph.owners) || JSON.stringify(replay.pending)!==JSON.stringify(graph.pending))
      throw Error('Locale namespace owners differ from pinned code');
    await compileClientEntries(translated,root);
    record.linkedBrowserImplementations = translated.browserValues.length;
    record.linkedBrowserPublicSurfaces = translated.browserValues.filter(row => row.whole).length;
    const iconEntries = translated.iconModules.map(entry => ({...entry, targets:[entry.index,...entry.components.map(c => c.target)]}));
    for (const icon of translated.iconModules) for (const suffix of ['artwork.ts','props.ts']) {
      const path = icon.path.replace('index.tsx',suffix);
      const dep = translated.client.find(c => c.path === path);
      referenceBytes(dep, 'upstream/adapters/' + path);
    }
    record.adapters = [...translated.svelte, ...translated.presentations, ...translated.adapted, ...iconEntries].map(entry => {
      const bytes = readFileSync(join(root, entry.source));
      const actual = createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
      if (actual !== entry.gitBlob) throw new Error('adapter source differs from pinned Git blob: ' + entry.path);
      const targets = entry.targets ?? [entry.target];
      return { path: entry.path, gitBlob: actual, targets: targets.map(path => ({
        path, sha256: hash(readFileSync(join(root, path)))
      })) };
    });
    record.automatedSteps = [];
    const steps = [
      ['Source conversion rules', process.execPath, ['--test', 'tools/port.test.mjs']],
      ['React/Svelte DOM, native patch comparison and lifecycle', process.execPath, ['node_modules/vitest/vitest.mjs', 'run', '--config', 'tools/ui-test/vitest.config.mjs']],
      ['Primary Svelte bundle and mounted view imports', process.execPath, ['tools/product-view-bundle.mjs']],
      ['Rust registry and wire contracts', 'cargo', ['test', '--locked', '--manifest-path', 'runtime/Cargo.toml']],
      ['Windows native CLI resource preparation', process.execPath, ['tools/prepare-windows-cli.mjs']],
      ['Tauri picker tests', 'cargo', ['test', '--locked', '--manifest-path', 'desktop/Cargo.toml']],
      ['Tauri desktop build', 'cargo', ['build', '--locked', '--manifest-path', 'desktop/Cargo.toml']]
    ];
    for (const [label, command, args] of steps) {
      execute(command, args, root);
      record.automatedSteps.push(label);
    }
    const dimensions=desktopWindowSpec(translated.adapted);
    const target=JSON.parse(execute('cargo',['metadata','--no-deps','--locked','--format-version','1','--manifest-path','desktop/Cargo.toml'],root)).target_directory;
    const fixture=desktopSettingsFixture(translated);
    const desktopExe=join(target,'debug','ported-desktop.exe');
    const primaryTitle=JSON.parse(readFileSync(join(root,'desktop/tauri.conf.json'),'utf8')).app.windows.find(win=>win.label==='main').title;
    record.nativeStartupRecovery=JSON.parse(execute('powershell.exe',['-NoProfile','-NonInteractive','-File',join(root,'tools/windows-crash-recovery.ps1'),
      '-Executable',desktopExe,'-UserDataOption',fixture.switch.slice(2),'-PrimaryTitle',primaryTitle],root));
    const referenceGui=process.env.DSH_WELCOME_REFERENCE_EXECUTABLE;
    record.welcomeWindow=JSON.parse(execute('powershell.exe',['-NoProfile','-NonInteractive','-File',join(root,'tools/windows-welcome.ps1'),
      '-Executable',desktopExe,'-UserDataOption',fixture.switch.slice(2),'-PrimaryTitle',primaryTitle,'-NodeExecutable',process.execPath,
      ...(referenceGui ? ['-ReferenceExecutable',referenceGui] : [])],root));
    record.primaryWindow=JSON.parse(execute('powershell.exe',['-NoProfile','-NonInteractive','-File',join(root,'tools/windows-primary-window.ps1'),
      '-Executable',desktopExe,'-UserDataOption',fixture.switch.slice(2),'-SettingsRelative',fixture.relative,
      '-ExpectedWidth',String(dimensions.width),'-ExpectedHeight',String(dimensions.height),
      '-MinWidth',String(dimensions.minWidth),'-MinHeight',String(dimensions.minHeight)],root));
    record.scope = 'Generated Rust values and scalar functions, finite wire domains, image-store reads, client files, SVG and workspace lifecycle, registry and desktop build';
    record.nativeDialogComparison = 'pending separate interactive source/port comparison';
    const referenceHostCompared = Boolean(process.env.DSH_INDEX_REFERENCE_RUNTIME && process.env.DSH_INDEX_REFERENCE_EXECUTABLE);
    record.desktopHostListenerOrder = referenceHostCompared
      ? 'compared with the pinned Windows distribution'
      : 'pending the original distribution paths in DSH_INDEX_REFERENCE_RUNTIME and DSH_INDEX_REFERENCE_EXECUTABLE';
    record.welcomeReference = referenceGui ? 'compared with the supplied original GUI' : 'pending DSH_WELCOME_REFERENCE_EXECUTABLE';
    record.status = referenceHostCompared && referenceGui ? 'automated-checks-passed' : 'reference-comparison-pending';
  } catch (error) {
    record.status = 'failed';
    record.error = error.message;
    process.exitCode = 1;
  }
  const folder = join(root, 'verification', 'windows');
  mkdirSync(folder, { recursive: true });
  const path = join(folder, record.at.replace(/:/g, '-') + '-' + record.role + '.json');
  writeFileSync(path, JSON.stringify(record, null, 2) + '\n', { flag: 'wx' });
  console.log(JSON.stringify(record, null, 2), '\n' + path);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  verifyWindows().catch(error => { console.error(error.message); process.exitCode = 1; });
}
