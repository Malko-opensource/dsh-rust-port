import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {nativeHostFaces,plainHostFace,erasedHostFace} from './host-faces.mjs';
import {referenceBytes} from './reference-values.mjs';
import { resourceEvidence } from './resource-evidence.mjs';
import { root } from './convert.mjs';
import { scopeOf, shipScopePath } from './ship-scope.mjs';

const codePath = /\.(?:[cm]?[jt]sx?|rs|cpp|cc|cxx|c|h|hpp|m|mm|py|sh|ps1|cmd|bat|nsh|nsi|go|swift|kt|java|wasm|node|svelte|vue)$/i;
const productTracks = new Set(['runtime', 'shell', 'ui']);
const complete = new Set(['rust-text-table-emitted','rust-typed-host-module-emitted','rust-node-core-emitted','rust-factory-emitted','rust-imports-emitted','rust-public-types-emitted', 'rust-linked-emitted', 'rust-facade-emitted', 'integrated', 'retained-in-product', 'replaced-in-product', 'svelte-emitted', 'client-preserved','client-typed-emitted', 'rust-contract-emitted', 'style-preserved', 'rust-brands-emitted', 'rust-set-emitted','rust-remote-errors-emitted','rust-wire-emitted','rust-scalar-emitted','rust-errors-emitted','rust-host-emitted']);
complete.add('rust-byte-guards-emitted');

function isProductInput(row) {
  if (productTracks.has(row.track)) {
    return codePath.test(row.path) || !!row.analysis || Boolean(row.targets?.length)
      || /(?:^|\/)(?:src|resources|assets|templates|prompts|skills)\//.test(row.path)
      || /\.(?:css|html|woff2?|wasm|json|ya?ml|toml|patch)$/.test(row.path) && !/(?:^|\/)README[.]/i.test(row.path)
      || /(?:^|\/)(?:CMakeLists\.txt|Cargo\.toml|package\.json)$/.test(row.path);
  }
  // Some shipped implementations and patches live outside the product package roots.
  return (row.track === 'dependency' && (codePath.test(row.path) || /\.patch$/.test(row.path))) || (/^scripts\//.test(row.path) && codePath.test(row.path));
}

export function completionStatus({onPending,onProduct} = {}) {
  const base = JSON.parse(readFileSync(resolve(root, 'upstream/baseline.json'), 'utf8'));
  const inventory = JSON.parse(readFileSync(resolve(root, 'inventory/all-files.json'), 'utf8'));
  const generated = JSON.parse(readFileSync(resolve(root,'upstream/translated.json'),'utf8'));
  const resources = resourceEvidence(generated.resources);
  const faces=generated.hostFaces;
  if (nativeHostFaces(faces)!==readFileSync(resolve(root,'runtime/src/host_faces.rs'),'utf8')) throw Error('Native host registry differs from the manifest');
  const definitions=new Map(faces.map(face=>[face.path,face]));
  if (definitions.size!==faces.length || new Set(faces.map(f=>f.specifier)).size!==faces.length)
    throw Error('Duplicate native host entry');
  const digest = createHash('sha256');
  const paths = new Set();
  const pending = Object.create(null);
  const entrypoints = new Map([
    ['apps/desktop/src/main.ts', false],
    ['packages/client/ui-renderer/src/client/renderer.ts', false],
    ['packages/boot/app-boot/src/index.ts', false]
  ]);
  let required = 0, filesCovered = 0;
  const coverage = { retainedResources: 0, retainedClientAndStyles: 0, convertedOrIntegrated: 0 };
  const completedCode = {generated:0,integratedOrReplaced:0};
  // Product scope from `npm run port:scope`: desktop-loaded, experimental packages, or outside.
  const scopeFile = resolve(root, shipScopePath);
  const scope = existsSync(scopeFile) ? JSON.parse(readFileSync(scopeFile, 'utf8')) : null;
  if (scope && scope.revision !== base.revision) throw Error('Product scope was computed for another revision');
  const byScope = Object.create(null);
  const scoped = (row, field) => {
    const bucket = byScope[scopeOf(scope, row.path)] ??= {required:0, retained:0, generated:0, integratedOrReplaced:0, pending:0};
    bucket[field]++;
  };
  if (base.revision !== inventory.revision || !base.inventoryHash || inventory.count !== inventory.files.length) {
    throw new Error('원본 판과 전체 파일 목록을 다시 생성해야 한다.');
  }
  for (const row of inventory.files) {
    if (paths.has(row.path)) throw new Error('duplicate source: ' + row.path);
    paths.add(row.path);
    digest.update(row.path + '\0' + row.blob + '\0');
    if (!isProductInput(row)) continue;
    required++;
    scoped(row, 'required');
    const whole = complete.has(row.status) || (['rust-emitted', 'rust-data-emitted'].includes(row.status) && row.completePublicSurface === true);
    const targetsExist = whole && row.targets?.length && row.targets.every(path => {
      try { return statSync(resolve(root, path)).isFile(); } catch { return false; }
    });
    onProduct?.(row,Boolean(targetsExist));
    if (entrypoints.has(row.path)) entrypoints.set(row.path, Boolean(targetsExist && ['integrated','replaced-in-product'].includes(row.status)));
    if (row.ruleIds.includes('package-resource') && resources.get(row.path)?.gitBlob !== row.blob) {
      throw Error('package resource mismatches the pinned tree: ' + row.path);
    }
    if (row.status==='rust-host-emitted'||definitions.has(row.path)) {
      const face=definitions.get(row.path);
      const result=face && (face.erased?erasedHostFace(row.path,referenceBytes(face)):{face:plainHostFace(row.path,referenceBytes(face))});
      if (!face || face.gitBlob!==row.blob || result?.face!==face.face || result?.publicTypes!==face.publicTypes ||
          row.status==='rust-host-emitted' && face.publicTypes)
        throw Error('Unproven native host module: '+row.path);
    }
    if (targetsExist) {
      if (row.verbatim) {
        const bytes = readFileSync(resolve(root, row.targets[0]));
        const blob = createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
        if (blob!==row.blob) throw Error('Verbatim adapter differs: '+row.path);
      }
      filesCovered++;
      if (row.status==='retained-in-product') { coverage.retainedResources++; scoped(row, 'retained'); }
      else if (['client-preserved','style-preserved'].includes(row.status)) { coverage.retainedClientAndStyles++; scoped(row, 'retained'); }
      else {
        coverage.convertedOrIntegrated++;
        if (row.status==='integrated'||row.status==='replaced-in-product') { completedCode.integratedOrReplaced++; scoped(row, 'integratedOrReplaced'); }
        else { completedCode.generated++; scoped(row, 'generated'); }
      }
    }
    else {
      pending[row.status] = (pending[row.status] ?? 0) + 1;
      scoped(row, 'pending');
      onPending?.(row);
    }
  }
  if (digest.digest('hex') !== base.inventoryHash || !required) throw new Error('고정 원본의 파일 목록과 일치하지 않는다.');
  const hostRows=inventory.files.filter(row=>row.hostRole);
  if (inventory.files.filter(r=>r.status==='rust-host-emitted').length!==faces.filter(face=>!face.publicTypes).length) throw Error('Native host entry count differs');
  const hosts={
    buildConfigs:new Set(hostRows.map(row=>row.hostRole.config)).size,
    entries:hostRows.filter(row=>row.path===row.hostRole.entry).length,
    dependencies:hostRows.filter(row=>row.hostRole.from).length,
    translatedPlugins:faces.filter(row=>row.face==='plugin').length,
    translatedEmptyNamespaces:faces.filter(row=>row.face==='namespace').length,
    syncedSchemas:generated.syncedConfigRows.flatMap(row=>row.declarations).filter(schema=>schema.project).length,
  };
  const scalarModules = generated.scalarModules ?? [];
  const functionBodies = {sourceFiles:0, functions:0, partialSourceFiles:0};
  for (const row of scalarModules) {
    if (!paths.has(row.path) || !statSync(resolve(root,row.target)).isFile()) throw Error('Missing generated scalar module: '+row.path);
    functionBodies.sourceFiles++;
    functionBodies.functions += row.functions.length;
    if (!row.whole) functionBodies.partialSourceFiles++;
  }
  const configRows = generated.pluginConfigs ?? [];
  const pluginConfigs = { sourceFiles:configRows.length, declarations:0, supportingSchemas:0 };
  for (const entry of configRows) {
    if (!paths.has(entry.path) || !statSync(resolve(root,entry.target)).isFile())
      throw Error('Missing native plugin configuration: '+entry.path);
    pluginConfigs.declarations += entry.declarations.filter(d=>!d.helper).length;
    pluginConfigs.supportingSchemas += entry.declarations.filter(d=>d.helper).length;
  }
  const errors = generated.errorModules ?? [];
  const errorClasses = {sourceFiles:errors.length, constructors:errors.reduce((n,row)=>n+row.classes.length,0), completeModules:errors.filter(row=>row.whole).length};
  const pendingEntrypoints = [...entrypoints].filter(([,covered]) => !covered).map(([path]) => path);
  const scalars = generated.partialScalars ?? [], forwards=generated.forwardedScalars ?? [];
  const types = generated.recordsOnWire.filter(row=>row.forwarding);
  const views = generated.uiProjections ?? [], preload=generated.preloadBindings?.wrappers ?? [];
  const listeners=generated.preloadBindings?.listeners ?? [];
  const pairs=generated.ipcSignatures?.pairs ?? [];
  const fragments=generated.ipcBodies?.bodies ?? [];
  const linkedFunctions=generated.linkedFunctions ?? [];
  const generatedBindings = {
    linkedBrowserValues:{files:generated.browserValues.filter(r=>r.runtimeLinks).length,
      runtime:generated.browserValues.filter(r=>r.runtimeLinks?.runtime).length,
      whole:generated.browserValues.filter(r=>r.runtimeLinks&&r.whole).length},
    packagedClientDiscovery:{available:(generated.packageClients??[]).length,
      nativeProfile:(generated.packageClients??[]).filter(row=>row.host).length},
    errorModuleFacades:(generated.errorFacadeModules??[]).length,
    supplementalUiComponents:(generated.supplementalUi??[]).reduce((n,r)=>n+r.components.length,0),
    projectionFacades:generated.projectionFacades?.length??0,
    nativeModuleImports:generated.importCoverage,
    configuredHostEntries:generated.configuredHostPlugins?.length??0,
    nodeCoreModules:{files:generated.coreModules?.length??0,functions:(generated.coreModules??[]).reduce((n,r)=>n+r.functions.filter(f=>f.exported).length,0)},
    byteGuards:generated.byteGuardCoverage??{whole:0,functions:0,calls:0},
    latestObservers:generated.latestObserverCoverage,
    errnoPredicates:generated.errnoPredicateCoverage,
    hostFunctionBodies:generated.hostFunctionCoverage,
    typedHostModules:generated.nativeHostCoverage,
    multiInputProjections:generated.multiInputCoverage,
    pathExpressions:generated.pathExpressionCoverage,
    nativeTextTables:{modules:generated.nativeTextTableModules?.length??0,tables:generated.nativeTextTableModules?.flatMap(r=>r.tables).length??0},
    stylesheetTypes:{owners:generated.stylesheetDeclarations?.length??0,
      concreteModules:generated.stylesheetDeclarations?.flatMap(o=>o.assets).filter(a=>a.declaration).length??0},
    stringLookups:generated.stringLookupCoverage,
    nodePathCalls:generated.nativePathCoverage,
    jsonSchemaValidators:generated.nativeJsonSchemaCoverage,
    originalHostDeclarations:generated.hostProjectBuild&&{projects:generated.hostProjectBuild.successfulProjects,sources:generated.hostProjectBuild.emittedSources},
    inferredMemberBodies:{sources:generated.compilerMembers?.length??0,
      functions:(generated.compilerMembers??[]).reduce((count,row)=>count+row.functions.length,0)},
    originalProjectDeclarations:generated.originalProjectBuild&&{projects:generated.originalProjectBuild.successfulProjects,
      declarations:generated.originalProjectBuild.emittedSources,used:[...generated.browserValues,...generated.browserTypes].filter(r=>r.originalProjectDeclaration).length,
      namedImports:[...generated.browserValues,...generated.browserTypes].filter(r=>r.namedTypeRoutes).length},
    nativeCleanup:generated.cleanupBindings?.bindings.length,
    nativeConstantModules:{files:generated.dataClosureModules?.length??0,whole:(generated.dataClosureModules??[]).filter(row=>row.whole).length,
      expressionFiles:generated.dataClosureFragments?.length??0,expressions:(generated.dataClosureFragments??[]).reduce((n,row)=>n+row.items.length,0)},
    conditionalValueBodies:{files:generated.nativeValueModules?.length??0,
      functions:(generated.nativeValueModules??[]).reduce((n,r)=>n+r.functions.length,0)},
    publicRecordConsumers:{files:generated.publicConsumerModules?.length??0,
      functions:(generated.publicConsumerModules??[]).reduce((n,r)=>n+r.functions.length,0)},
    publicTypeModules:{files:generated.publicTypeModules?.length ?? 0,whole:(generated.publicTypeModules??[]).filter(r=>r.whole).length},
    predicateConsumers:{files:generated.predicateConsumerModules?.length ?? 0,functions:generated.predicateConsumerCoverage?.generated ?? 0},
    nativePredicates:{files:generated.predicateModules?.length ?? 0,
      functions:generated.predicateCoverage?.emitted ?? 0},
    linkedFunctions:{files:linkedFunctions.length,whole:linkedFunctions.filter(row=>row.whole).length,
      functions:linkedFunctions.reduce((count,row)=>count+row.functions.filter(f=>f.kind!=='expression').length,0),
      expressions:generated.linkedCallCoverage.expressions??0,importedPackages:generated.linkedBuildEvidence?.length??0},
    publishedTypeInference:{implementations:generated.browserValues.filter(r=>r.publishedTypeImports).length,
      supportingTypes:generated.browserTypes.filter(r=>r.publishedTypeImports).length,
      runtimeChecks:generated.browserValues.filter(r=>r.runtimeLinks?.publishedImports).length},
    clientSurfaces:{implementationFiles:generated.browserValues.filter(row=>row.linkedSurface).length,
      supportingFiles:generated.browserTypes.filter(row=>row.linkedSurface).length},
    ipcBodies:{fragments:fragments.length,mounted:fragments.filter(row=>row.status==='mounted-fragment').length},
    moduleFacades:{files:generated.moduleFacades?.length ?? 0,names:(generated.moduleFacades ?? []).reduce((n,row)=>n+row.exports.length,0)},
    literalInitializers:{files:generated.initializerModules?.length ?? 0,
      declarations:(generated.initializerModules ?? []).reduce((n,row)=>n+row.items.length,0)},
    recordFunctions:{files:generated.recordFunctions?.length ?? 0,
      functions:(generated.recordFunctions ?? []).reduce((n,row)=>n+row.functions.length,0)},
    ipcTypes:{pairedChannels:pairs.length,typed:pairs.filter(row=>row.status==='typed').length},
    scalarDeclarations:{files:scalars.length, names:scalars.reduce((n,row)=>n+row.exports.length,0)},
    scalarReexports:{files:forwards.length, names:forwards.reduce((n,row)=>n+row.exports.length,0)},
    typeReexports:{files:types.length, names:types.reduce((n,row)=>n+row.forwarding.length,0)},
    uiProjections:{completeFiles:views.filter(row=>row.whole).length, partialFiles:views.filter(row=>!row.whole).length,
      components:views.reduce((n,row)=>n+row.components.length,0), helpers:views.reduce((n,row)=>n+row.values.length,0)},
    preload:{lowered:preload.filter(row=>row.status==='lowered').length, partial:preload.filter(row=>row.status==='partial').length,
      listeners: listeners.length, loweredListeners:listeners.filter(row=>row.status==='lowered').length},
  };
  return { revision: base.revision, byScope: scope ? byScope : 'run npm run port:scope -- <original repository>', ready: filesCovered === required && !pendingEntrypoints.length, pendingEntrypoints, required, filesCovered, coverage, completedCode, generatedBindings, hosts, functionBodies, pluginConfigs, errorClasses, remaining: required - filesCovered, pending };
}

export function firstPassIntersection(files,product){
  const result={coveredWithOutput:0,coveredWithoutOutput:0,pendingWithOutput:0,pendingWithoutOutput:0,outsideProductInputs:0};
  const seen=new Set();
  for(const row of files){
    if(seen.has(row.path))throw Error('Duplicate first-pass source '+row.path);
    seen.add(row.path);
    const prior=product.get(row.path);
    if(!prior){result.outsideProductInputs++;continue;}
    if(row.gitBlob!==prior.blob)throw Error('First-pass source differs from product '+row.path);
    const field=(prior.covered?'covered':'pending')+(row.outputs.length?'WithOutput':'WithoutOutput');
    result[field]++;
  }
  return result;
}

export function requireCompletePort() {
  const status = completionStatus();
  if (!status.ready) throw new Error('코드 이식 중이다. 제품에 통합할 항목 ' + status.remaining + '개가 남아 Windows 검증을 보류한다.');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const product=new Map();
  const status=completionStatus({onProduct:(row,covered)=>product.set(row.path,{blob:row.blob,covered})});
  const index=resolve(root,'first-pass/index.json');
  if(existsSync(index)){
    const summary=JSON.parse(readFileSync(index,'utf8'));
    if(summary.revision===status.revision){
      if(!/^[0-9a-f]{64}\/sources\.json$/.test(summary.manifest))throw Error('Invalid first-pass snapshot path');
      const bytes=readFileSync(resolve(root,'first-pass',summary.manifest));
      if(!summary.manifest.startsWith(createHash('sha256').update(bytes).digest('hex')+'/'))throw Error('Changed first-pass source list');
      const snapshot=JSON.parse(bytes);
      if(snapshot.revision!==status.revision)throw Error('First-pass source revision differs');
      status.firstPass=firstPassIntersection(snapshot.files,product);
    }
  }
  console.log(JSON.stringify(status, null, 2));
}
