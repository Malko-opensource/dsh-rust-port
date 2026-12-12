// Generates tools/ui-primitive-adapters.json: the adapter table a TSX→Svelte converter uses for imports of
// @deepseek-ai/dsh-client-ui-primitives/client. Exports, prop lists (every union branch), optionality, declared
// types, destructuring defaults, renderable props and nested renderable paths come from the TypeScript checker run
// over the pinned original package (841f76d, runnable copy below); Svelte targets and semantic notes come from the
// hand-checked table in this file; each component's Svelte target is parsed to confirm it accepts every declared prop.
// Run:   node tools/ui-primitive-adapters.mjs            (write the table)
//        node tools/ui-primitive-adapters.mjs --check    (exit 1 when the written table differs)
// Flags: --usage   recount blockedDesktopUses (runs tools/port-gaps.mjs --files; reads the pinned reference repo)
//        --parity <vitest json report>  recount parityCases from a report of the two parity suites
// Without the flags those two counts are carried over from the existing table.
import ts from '../node_modules/typescript/lib/typescript.js';
import {existsSync,readFileSync,writeFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {dirname,join,relative} from 'node:path';
import {fileURLToPath} from 'node:url';

const ROOT=fileURLToPath(new URL('../',import.meta.url));
const OUT=join(ROOT,'tools/ui-primitive-adapters.json');
export const ORIGINAL='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/';
const PACKAGE=ORIGINAL+'packages/client/ui-primitives/';
const CLIENT=PACKAGE+'src/client/';
const REVISION='841f76d3c51966375ebed9b25512ebce4ac02079';
const REFERENCE='/Volumes/Backup/atlas-bot/reference/deepseek-harness';

const P='app/src/primitives/';
const ported='app/src/ported/packages/client/ui-primitives/src/client/';
const projected='app/src/projected-ui/packages/client/ui-primitives/src/client/';
const def=path=>({path,import:'default'});
const named=(path,name)=>({path,import:'named',...(name?{name}:{})});

// export -> [svelte target (null: not ported), notes?, extra?]. extra.kind overrides the derived kind; args/returns
// describe the Svelte form of a hook; imperative documents a React ref handle.
const T={
  UserMessageBubble:[def(P+'UserMessageBubble.svelte')],
  StateDot:[def(P+'StateDot.svelte')],
  DisclosureRow:[def(P+'DisclosureRow.svelte'),'React.memo dropped; Svelte re-renders only changed bindings.'],
  InspectButton:[def(P+'InspectButton.svelte')],
  AnimatedRows:[def(P+'AnimatedRows.svelte'),'Class component: getSnapshotBeforeUpdate/componentDidUpdate became $effect.pre/$effect keyed on rowKeys, ready and resetKey; the first run (mount) is skipped as React does.'],
  useRowDragPreview:[named(P+'hooks.svelte.js'),'Hook: call during component init. className and inheritedProperties may be getters; changing either clears the active preview (React rebuilt the memo). Returns a stable {start, clear}.',{kind:'hook',args:['className: string | () => string','inheritedProperties?: string[] | () => string[]']}],
  TextShimmer:[def(P+'TextShimmer.svelte'),'React context DecorativeCopy → Svelte context (text-shimmer-context.js). A nested TextShimmer must receive its text as the string prop children={text}, not as a snippet, to get the generated decorative copy.'],
  Button:[def(P+'Button.svelte'),'Native button attributes pass through with React names (onClick, tabIndex, aria-*) via nativeControlProps. Extra Svelte-only props: element (bindable), ref (callback or {current}), attach (action).'],
  ZoomControls:[def(P+'ZoomControls.svelte'),'Imperative handle: React useImperativeHandle(ref, {showZoom}) → pass ref (a {current} object or a callback, filled with {showZoom} while mounted) or bind:this={controls} and call controls.showZoom(value). The document preview keeps its generated copy (app/src/documents/ZoomControls.svelte, tools/document-views.mjs).',{imperative:{react:'ref: Ref<ZoomControlsHandle>',svelte:'ref={handleRef} ({current} or callback) or bind:this={instance}; instance.showZoom(value: number | undefined)'}}],
  DOCUMENT_ZOOM:[named(P+'document-zoom.ts')],
  Pill:[def(P+'Pill.svelte'),'Renders a span without onClick, a button with it.'],
  SegmentedTabs:[def(P+'SegmentedTabs.svelte'),'label is the tablist accessible name (string); items[].label is renderable (snippet, text, or an array).'],
  Tag:[def(P+'Tag.svelte')],
  PathLabel:[def('app/src/documents/PathLabel.svelte'),'Lives in app/src/documents; extra attributes pass through with React names.'],
  MarqueeText:[def(P+'MarqueeText.svelte')],
  useHoverMarquee:[named(P+'marquee.svelte.js'),'Hook: call during component init. text is a {current} DOM ref to the MarqueeText element (popupRef/popupDomRef or {current:null} bound with bind:this), as React RefObject; not a getter. options is an object whose hold may be a getter property ({get hold(){return hold;}}) to follow a prop. Returns {onPointerEnter, onPointerLeave} with React names: spread through nativeControlProps on a DOM element, or pass to a ported component as is.',{kind:'hook',args:['text: { current: HTMLElement | null }','options?: { hold?: boolean } (hold may be a getter property)'],returns:'{ onPointerEnter(event), onPointerLeave() }'}],
  Switch:[def(P+'Switch.svelte')],
  SegmentedControl:[def('app/src/statistics/SegmentedControl.svelte'),'Lives in app/src/statistics (element-tree projection, React prop names).'],
  Checkbox:[def(P+'Checkbox.svelte'),'Controlled like React: the checked prop wins after onChange.'],
  Input:[def(P+'Input.svelte'),'Native input attributes pass through with React names. onChange follows React: on a text-like input it fires on every edit (native input event) and a controlled value the owner did not take is written back; on checkbox/radio/file it is the native change event. element is bindable on the <input>; attach takes an action (Tooltip anchor).'],
  InlineEditor:[def(P+'InlineEditor.svelte'),'Autofocuses on mount; the textarea height is refit in $effect after each value change (React useLayoutEffect after commit).'],
  Menu:[def(P+'Menu.svelte'),'Renderable nested paths (see snippets): items[].label, items[].icon, anchor, footer. anchorRef is a {current} ref; returnFocus/isExternalTrigger are plain callbacks. A Menu inside a Modal registers its body portal with the Modal (keys reach Modal onKeyDownCapture).'],
  MenuItemButton:[def(P+'MenuItemButton.svelte')],
  MenuSurface:[def(P+'MenuSurface.svelte'),'forwardRef → ref prop (callback or {current}) or bind:element. style may be a string or a React-style object; visibility is also accepted as its own prop.'],
  MENU_TRANSITION_MS:[named('app/src/component-menu.js')],
  MenuGroup:[named(projected+'MenuGroup/index.js'),'Element-tree projection (projected-ui).'],
  observeStickyMenuGroups:[named(projected+'MenuGroup/index.js')],
  useAnchoredMaxHeight:[named(P+'hooks.svelte.js'),'Hook: call during component init. ref is a {current} ref (a reactive ref re-fits on change); cap/margin are numbers or getters; signal must be a getter. Returns {current: number} instead of a number.',{kind:'hook',args:['ref: {current}','cap: number | () => number','signal?: () => unknown','margin?: number | () => number'],returns:'{ current: number }'}],
  useDismissOnOutsidePointer:[named(P+'hooks.svelte.js'),'Hook: call during component init. open must be a getter; root/portal are {current} refs. setOpen is called as given at event time, so emit a closure that reads the owner prop (value => setOpen(value)); React re-subscribed when setOpen changed.',{kind:'hook',args:['root: {current}','open: () => boolean','setOpen: (open: boolean) => void (closure reading the current handler)','portal?: {current}']}],
  HoverCard:[def(P+'HoverCard.svelte'),'createPortal → node appended to document.body. React delivers portal pointer/focus events to the anchor through the component tree; the port re-attaches the same handlers on the portal span and ignores enter/leave whose relatedTarget stays inside anchor+card, which reproduces React enter/leave. useId → $props.id() (anchor-name text differs).'],
  HoverCardGroup:[def(P+'HoverCardGroup.svelte'),'as="div"|"span" via svelte:element. Grouped cards forward their portal pointerover/pointerout capture events to the group (React tree bubbling).'],
  usePointerGrace:[named('app/src/menu-hooks.svelte.js'),'Hook: call during component init; close is read at fire time.',{kind:'hook'}],
  ShortcutKeys:[def(P+'ShortcutKeys.svelte')],
  observeComposition:[named(ported+'keyboard-composition.ts')],
  focusWithoutRing:[named(ported+'focus.ts')],
  isMobileDevice:[named(ported+'focus.ts')],
  closeTopModal:[named(P+'modal-layer.ts')],
  isBehindModal:[named(P+'modal-layer.ts')],
  modalSelector:[named(P+'modal-layer.ts')],
  useModalLayer:[named(P+'hooks.svelte.js'),'Hook: call during component init. dialog is a {current} ref (reactive refs re-attach); open must be a getter; onClose is called as-is, so pass () => latestOnClose() to read a changing prop. Lower level: attachModal(element, onClose) in modal-layer.ts.',{kind:'hook',args:['dialog: {current}','open: () => boolean','onClose: () => void']}],
  Modal:[def(P+'Modal.svelte'),'createPortal → body attachment. children/footer are snippets or text. onKeyDownCapture also receives keys from body portals created inside the dialog (Menu, HoverCard, nested Modal), as React delivers portal events through the owner tree (popup-dom providePortalOwner).'],
  RiskConfirmation:[def(P+'RiskConfirmation.svelte')],
  ConnectionIndicator:[def(P+'ConnectionIndicator.svelte')],
  FishLogo:[def('app/src/shell-views/FishLogo.svelte'),'Also re-exported from app/src/shell-views/FishLogo.js.'],
  FISH_LOGO_PATH:[named('app/src/shell-views/FishLogo.svelte')],
  FISH_LOGO_VIEWBOX:[named('app/src/shell-views/FishLogo.svelte')],
  BrandWordmark:[named(projected+'BrandWordmark/index.js')],
  ReferenceIconMedium:[named(projected+'ReferenceIcon/index.js')],
  ReferenceIconRegular:[named(projected+'ReferenceIcon/index.js')],
  LinkIconMedium:[def(P+'LinkIconMedium.svelte'),'Wrapper over the generated element tree (app/src/markdown/generated/LinkIcon.js), serialized without xmlns.'],
  LinkIconRegular:[def(P+'LinkIconRegular.svelte'),'Wrapper over the generated element tree (app/src/markdown/generated/LinkIcon.js), serialized without xmlns.'],
  classifyLinkPath:[named('app/src/markdown/generated/LinkIcon.js')],
  FileTypeIcon:[def(P+'FileTypeIcon.svelte')],
  classifyFileType:[named(ported+'file-classification.js')],
  fileExtension:[named(ported+'file-classification.js')],
  UserTextRun:[def(P+'UserTextRun.svelte'),'Also projected at '+projected+'user-text/UserTextRun.svelte.'],
  ReferenceChip:[def(P+'ReferenceChip.svelte'),'contextMenuProps keeps React names (onContextMenu, onKeyDown, tabIndex); nativeControlProps maps them.'],
  Tooltip:[def(P+'Tooltip.svelte'),'React cloneElement(children) → a children snippet (attach, anchorEvents); see snippets.children for the DOM and component anchor forms.'],
  pointerModality:[named(ported+'input-modality.ts')],
  Toast:[def(P+'Toast.svelte'),'icon is text or a snippet; anchor is an element.'],
  fileSizeText:[named(ported+'file-size.ts')],
  writeClipboard:[named(ported+'clipboard.ts')],
  DraggableImage:[def('app/src/attachments/DraggableImage.svelte'),'Lives in app/src/attachments; no parity case (drag gestures).'],
  useClipboardCopy:[named('app/src/transcript-actions/use-clipboard-copy.svelte.js'),'Hook: call during component init; pass the text as a getter.',{kind:'hook'}],
  SettingsForm:[def(P+'SettingsForm.svelte'),'onDiscard runs once on unmount (onDestroy) with the latest prop.'],
  SettingsSecretField:[def(P+'SettingsSecretField.svelte')],
  SettingsValueField:[def(P+'SettingsValueField.svelte'),'help.content is text or a snippet; numeric → inputmode="numeric"; onEdit fires on input like React onChange.'],
  SettingsFormModel:[named(ported+'settings-form/form-model.ts')],
  settingsNumberField:[named(ported+'settings-form/form-model.ts')],
  settingsTextField:[named(ported+'settings-form/form-model.ts')],
  CODE_HIGHLIGHT_EXTENSIONS:[named('app/src/markdown/generated/code-language.js')],
  languageForPath:[named('app/src/markdown/generated/code-language.js')],
  useCodeHighlighter:[named(P+'code-highlighting.svelte.js'),'Hook: call during component init with the language as a getter. Returns {current: highlighter}; current changes when the language changes or a grammar finishes loading (React useSyncExternalStore + useCallback), so read highlighter.current(code) inside markup or $derived.',{kind:'hook',args:['language: string | undefined | () => string | undefined'],returns:'{ current: (code: string) => HighlightSpan[][] | undefined }'}],
  relativeTime:[named(ported+'relative-time.ts')],
  isDarwinDesktop:[named(ported+'darwin-desktop.ts')],
  JsonTree:[null,'Not ported (850-line original; only JsonStringSVGMarkup.svelte is projected). No blocked desktop file imports it.'],
  TerminalBlock:[def(P+'TerminalBlock.svelte')],
  DEFAULT_TERMINAL_MAX_LINES:[named(P+'TerminalBlock.svelte'),'Exported from the component module script.'],
  CommandText:[def(P+'CommandText.svelte'),'Overflow measured in $effect after the new text is in the DOM (React useLayoutEffect after commit).'],
  ReadBlock:[def('app/src/markdown/ReadBlock.svelte')],
  DEFAULT_READ_MAX_LINES:[named('app/src/markdown/ReadBlock.svelte')],
  DiffBlock:[def(P+'DiffBlock.svelte'),'Toolbar from the generated CodeToolbar; jsdiff line diff ported to line-patch.js.'],
  DEFAULT_DIFF_MAX_LINES:[named(P+'DiffBlock.svelte')],
  diffTotals:[named(P+'DiffBlock.svelte')],
  SearchBlock:[def(P+'SearchBlock.svelte'),'Discriminated props: kind "matches" with files, or "paths" with paths.'],
  DEFAULT_SEARCH_MAX_LINES:[named(P+'SearchBlock.svelte')],
  WebBlock:[def(P+'WebBlock.svelte'),'kind "search" | "fetch"; the answer renders through MarkdownText (app/src/markdown/Markdown.svelte).'],
  CodeBlock:[def(P+'CodeBlock.svelte'),'Wrapper mounting the generated CodeBlock (app/src/markdown/generated/CodeBlock.js); app/src/documents/CodeBlock.svelte is the same wrapper.'],
  FenceCodeBlock:[def(P+'FenceCodeBlock.svelte'),'Wrapper rendering the generated element tree through markdown/Nodes.svelte.'],
  FenceMathBlock:[def(P+'FenceMathBlock.svelte'),'Wrapper rendering the generated element tree through markdown/Nodes.svelte.'],
  JsonBlock:[def(P+'JsonBlock.svelte')],
  MarkdownDelegateProvider:[def(P+'MarkdownDelegateProvider.svelte'),'renderCode is a snippet taking the fence info ({lang, code, streaming, meta}); the provider wraps it so the generated Markdown renderer mounts it through FenceSnippet.svelte. Other members are plain values/callbacks; changes reach rendered Markdown (context holds a getter).'],
  useMarkdownDelegate:[named(P+'markdown-delegate.js'),'Call during component init. Returns a reactive accessor: read delegate.openFile etc. at use time (do not destructure at init); renderCode is the provider snippet: {@render delegate.renderCode(fence)}.',{kind:'hook',returns:'reactive accessor { openExternalLink, openFile, fileImages, getTriggerProps, renderCode }'}],
  DetailDocument:[def(P+'DetailDocument.svelte'),'Renders MarkdownText with omitHtml; images → pathImages.'],
  detailDocumentState:[named(P+'DetailDocument.svelte'),'Re-exported from '+projected+'DetailDocument/values.js.'],
  useDetailDocumentLabels:[named(P+'detail-document-labels.svelte.js'),'Hook: takes the copy or a getter and returns {current: labels}; labels keep identity while strings are equal. Pure form: detailDocumentLabels(copy, previous).',{kind:'hook',returns:'{ current: DetailDocumentLabels }'}],
  MarkdownText:[def(P+'MarkdownText.svelte'),'Alias of app/src/markdown/Markdown.svelte (generated MarkdownText mounted through Mounted.svelte).'],
  extractMarkdownPlainText:[named('app/src/markdown/generated/plain-text.js')],
  ICON_MEDIUM_STROKE:[named(ported+'icons/index.ts')],
  ICON_REGULAR_STROKE:[named(ported+'icons/index.ts')],
  ICON_SYMBOLS:[named(ported+'icons/index.ts')],
  GuideArtworkBrowser:[def('app/src/GuideArtworkBrowser.svelte')],
  GuideArtworkFiles:[def('app/src/GuideArtworkFiles.svelte')],
  ImageLightbox:[def(P+'ImageLightbox.svelte'),'createPortal → body action.'],
  QuotePreview:[def(P+'QuotePreview.svelte'),'Built on HoverCard (inline, grouped, fitContent, openDelayMs 0).'],
  formatQuoteText:[named(ported+'markdown/quote-text.ts')],
  apply:[null,'Cordis plugin entry (no-op); not a UI export. Omit from converted imports.',{kind:'plugin-entry'}],
};
for(const k of ['AutoReviewMedium','AutoReviewRegular','FullAccessMedium','FullAccessRegular','ReadOnlyMedium','ReadOnlyRegular','WorkspaceWriteMedium','WorkspaceWriteRegular'])
  T['PermissionIcon'+k]=[named(projected+'PermissionIcon/index.js')];
for(const k of ['Terminal','Loop','Subagent','Search','Default']) T['PluginArtwork'+k]=[named(projected+'plugin-artwork/index.js')];

// Svelte forms of renderable props whose shape is not "snippet without arguments, text, or an array of those".
const SNIPPET_OVERRIDES={
  Tooltip:{children:{kind:'anchor-snippet',params:['attach','anchorEvents'],
    dom:'<button type="button" use:attach {...anchorEvents({ onclick: ownClick })}>{label}</button>',
    component:'<Button attach={attach} ref={ownRef} {...anchorEvents({ onClick: ownClick })}>{label}</Button>',
    notes:'React clones its single child, merging the child ref and chaining the child handlers before its own. Svelte components reject use: directives, so a DOM anchor gets use:attach and a ported component anchor gets attach={attach} (componentAnchors lists every component the pinned sources place directly under a Tooltip, with whether its port accepts attach). Pass the anchor own handlers into anchorEvents (Svelte onclick or React onClick names both work); they run first, as in React. The anchor keeps its own ref/bind:this. anchorEvents uses focusin/focusout, so focus inside a wrapper anchor counts.'}},
  MarkdownDelegateProvider:{renderCode:{kind:'snippet',params:['fence'],fence:'{ lang, code, streaming, meta }',
    notes:'{#snippet renderCode(fence)}…{/snippet}: replaces React renderCode(fence) => ReactNode for fenced code with a language.'}},
};

const PROP_NOTE='Props keep their React names (className, onClick, tabIndex, aria-*); a ported primitive maps native ones itself.';

// ---------------------------------------------------------------------------------------------------------------
// TypeScript extraction over the original package.

function createProgram() {
  const configPath=PACKAGE+'tsconfig.json';
  const config=ts.readConfigFile(configPath,ts.sys.readFile);
  const parsed=ts.parseJsonConfigFileContent(config.config,ts.sys,PACKAGE,undefined,configPath);
  const options={...parsed.options,noEmit:true,composite:false,incremental:false,declaration:false,declarationMap:false,
    sourceMap:false,tsBuildInfoFile:undefined,skipLibCheck:true,types:[]};
  // The workspace utilities have no built lib/ in the runnable install: resolve them to their sources.
  options.paths={...options.paths,
    '@deepseek-ai/dsh-util-code-language':['./packages/util/code-language/src/index.ts'],
    '@deepseek-ai/dsh-util-workspace-path':['./packages/util/workspace-path/src/index.ts'],
    '@deepseek-ai/dsh-util-file-drag':['./packages/util/file-drag/src/index.ts'],
    '@deepseek-ai/dsh-client-store':['./packages/client/store/src/index.ts']};
  options.baseUrl=ORIGINAL;
  return ts.createProgram({rootNames:[CLIENT+'index.ts'],options,projectReferences:undefined});
}

const isExternal=declaration=>/[\\/]node_modules[\\/]/.test(declaration.getSourceFile().fileName);
const owner=declaration=>relative(CLIENT,declaration.getSourceFile().fileName).split('\\').join('/');

export function extract() {
  const program=createProgram();
  const checker=program.getTypeChecker();
  const index=program.getSourceFile(CLIENT+'index.ts');
  if(!index) throw Error('original index.ts not found under '+CLIENT);
  const text=(type)=>checker.typeToString(type,undefined,ts.TypeFormatFlags.NoTruncation|ts.TypeFormatFlags.UseAliasDefinedOutsideCurrentScope);
  const short=(value)=>value.length>240?value.slice(0,237)+'...':value;

  // 'node' for ReactNode-like types; {params, returns:'node'} for render functions; null otherwise.
  function renderable(type,seen=new Set()) {
    if(seen.has(type)) return null;
    seen.add(type);
    const alias=type.aliasSymbol?.name;
    if(alias==='ReactNode' || alias==='ReactElement') return 'node';
    const symbol=type.getSymbol()?.name;
    if((symbol==='ReactElement' || symbol==='ReactPortal' || symbol==='Element') && type.getSymbol()?.declarations?.some(isExternal)) return 'node';
    if(type.isUnion()) {
      let fn=null;
      for(const part of type.types) {
        const result=renderable(part,seen);
        if(result==='node') return 'node';
        fn??=result;
      }
      return fn;
    }
    for(const signature of type.getCallSignatures()) {
      if(renderable(signature.getReturnType(),seen)==='node') return {params:signature.parameters.map(p=>p.name),returns:'node'};
    }
    return null;
  }
  const libraryType=type=>{
    const declarations=(type.getSymbol() ?? type.aliasSymbol)?.declarations ?? [];
    return declarations.length>0 && declarations.every(d=>isExternal(d) || /lib\.[\w.]+\.d\.ts$/.test(d.getSourceFile().fileName));
  };
  // Renderable members below a prop: paths like items[].label or help.content.
  // A type met again below itself (Menu items[].submenu[] holds the same entries as items[]) is recorded as
  // {sameAs: path}: its renderable members follow the rules of that earlier path.
  function nested(type,path,out,depth,seen) {
    if(seen.has(type)) { if(seen.get(type)!==path) out[path]={sameAs:seen.get(type)}; return; }
    if(depth>4) return;
    seen.set(type,path);
    const parts=type.isUnion()?type.types:[type];
    for(const part of parts) {
      if(part.flags & (ts.TypeFlags.Primitive|ts.TypeFlags.Literal|ts.TypeFlags.Never|ts.TypeFlags.Unknown|ts.TypeFlags.Any)) continue;
      if(checker.isArrayType(part) || checker.isTupleType(part)) {
        for(const element of checker.getTypeArguments(part)) nested(element,path+'[]',out,depth+1,seen);
        continue;
      }
      if(!(part.flags & ts.TypeFlags.Object) || part.getCallSignatures().length>0 || libraryType(part)) continue;
      for(const property of checker.getPropertiesOfType(part)) {
        const declaration=property.valueDeclaration ?? property.declarations?.[0];
        if(declaration && isExternal(declaration)) continue;
        const propertyType=checker.getTypeOfSymbol(property);
        const key=path+'.'+property.name;
        const kind=renderable(propertyType);
        if(kind) out[key]=kind; else nested(propertyType,key,out,depth+1,seen);
      }
    }
  }
  // Destructuring defaults of the component's first parameter, read from the declaration. A wrapper that passes a
  // prop through to a local component in the same file (LinkIconRegular → LinkIconArtwork) gets that component's
  // default for it, since the wrapper's caller sees that default.
  function bindingDefaults(fn) {
    const parameter=fn?.parameters?.[0];
    const defaults={}, names=[];
    if(parameter && ts.isObjectBindingPattern(parameter.name)) {
      for(const element of parameter.name.elements) {
        if(element.dotDotDotToken) continue;
        const name=(element.propertyName ?? element.name).getText();
        names.push(name);
        if(element.initializer) defaults[name]=element.initializer.getText();
      }
    }
    return {defaults,names,parameter};
  }
  function defaultsOf(declaration) {
    const fn=functionOf(declaration);
    const own=bindingDefaults(fn);
    const defaults={...own.defaults};
    if(!fn?.body) return defaults;
    const local=new Map();
    for(const statement of declaration.getSourceFile().statements) {
      if(ts.isFunctionDeclaration(statement) && statement.name) local.set(statement.name.text,statement);
    }
    const visit=node=>{
      if((ts.isJsxSelfClosingElement(node) || ts.isJsxOpeningElement(node)) && local.has(node.tagName.getText()) && local.get(node.tagName.getText())!==fn) {
        const inner=bindingDefaults(local.get(node.tagName.getText()));
        const spreadsProps=node.attributes.properties.some(a=>ts.isJsxSpreadAttribute(a) && own.parameter && !ts.isObjectBindingPattern(own.parameter.name) && a.expression.getText()===own.parameter.name.getText());
        for(const attribute of node.attributes.properties) {
          if(!ts.isJsxAttribute(attribute)) continue;
          const name=attribute.name.getText(), value=attribute.initializer;
          const passed=value && ts.isJsxExpression(value) && value.expression?.getText()===name && own.names.includes(name);
          if(passed && !(name in defaults) && name in inner.defaults) defaults[name]=inner.defaults[name];
        }
        if(spreadsProps) for(const [name,value] of Object.entries(inner.defaults)) defaults[name]??=value;
      }
      ts.forEachChild(node,visit);
    };
    visit(fn.body);
    return defaults;
  }
  function functionOf(node) {
    if(!node) return null;
    if(ts.isFunctionDeclaration(node) || ts.isFunctionExpression(node) || ts.isArrowFunction(node)) return node;
    if(ts.isVariableDeclaration(node)) return functionOf(node.initializer);
    if(ts.isCallExpression(node)) { for(const argument of node.arguments) { const fn=functionOf(argument); if(fn) return fn; } }
    if(ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isSatisfiesExpression?.(node)) return functionOf(node.expression);
    return null;
  }
  function propsOf(propsType,destructured=new Set()) {
    const branches=propsType.isUnion()?propsType.types.filter(t=>!(t.flags&(ts.TypeFlags.Undefined|ts.TypeFlags.Null))):[propsType];
    const props={}, native=new Set(), variants=[];
    for(const branch of branches) {
      const required=[], optionals=[], discriminants={};
      for(const property of checker.getPropertiesOfType(branch)) {
        const declarations=property.declarations ?? [];
        if(declarations.length>0 && declarations.every(isExternal)) {
          for(const d of declarations) if(d.parent && (ts.isInterfaceDeclaration(d.parent) || ts.isTypeLiteralNode(d.parent))) native.add(d.parent.name?.text ?? 'native attributes');
          // Native attributes stay under restProps, except the ones the component names itself (className,
          // children): those are part of its contract, and children is renderable.
          if(!destructured.has(property.name)) continue;
        }
        const type=checker.getTypeOfSymbol(property);
        const optional=(property.flags & ts.SymbolFlags.Optional)!==0;
        (optional?optionals:required).push(property.name);
        const nonNullable=checker.getNonNullableType(type);
        if(nonNullable.isLiteral?.() || (nonNullable.flags & ts.TypeFlags.BooleanLiteral)) discriminants[property.name]=text(nonNullable);
        const entry=props[property.name] ??= {type:'',types:[],optional,branches:0};
        entry.optional ||= optional;
        if(!entry.types.includes(text(type))) entry.types.push(text(type));
        entry.branches+=1;
        const kind=renderable(type);
        if(kind) entry.renderable=kind;
        else {
          const paths={};
          nested(type,property.name,paths,0,new Map());
          // Keep a recursive reference only when the path it repeats has renderable members.
          for(const [key,kind] of Object.entries(paths)) {
            if(kind.sameAs && !Object.entries(paths).some(([other,value])=>!value.sameAs && other.startsWith(kind.sameAs))) delete paths[key];
          }
          if(Object.keys(paths).length) entry.nestedRenderable={...entry.nestedRenderable,...paths};
        }
      }
      // Requiredness is per branch: FileTypeIcon requires path (context optional) in one branch and kind in the other.
      variants.push({discriminants,required,optional:optionals});
    }
    for(const entry of Object.values(props)) {
      // A prop present in only some union branches is optional for the component as a whole.
      if(entry.branches<branches.length) { entry.inBranches=true; entry.optional=true; }
      entry.type=short(entry.types.join(' | '));
      if(entry.native) entry.native=true;
      delete entry.branches; delete entry.types;
    }
    return {props,native:[...native].sort(),variants:branches.length>1?variants:undefined};
  }
  function signatureOf(signature) {
    return {
      args:signature.parameters.map(p=>{
        const declaration=p.valueDeclaration;
        const optional=!!(declaration && (declaration.questionToken || declaration.initializer || declaration.dotDotDotToken));
        return `${declaration?.dotDotDotToken?'...':''}${p.name}${optional && !declaration?.dotDotDotToken?'?':''}: ${short(text(checker.getTypeOfSymbol(p)))}`;
      }),
      returns:short(text(signature.getReturnType())),
    };
  }

  const values=[], types=[];
  const moduleSymbol=checker.getSymbolAtLocation(index);
  for(const symbol of checker.getExportsOfModule(moduleSymbol)) {
    const target=symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
    const declaration=target.valueDeclaration ?? target.declarations?.[0];
    const specifier=symbol.declarations?.[0];
    const typeOnly=!(target.flags & ts.SymbolFlags.Value) || (specifier && ts.isExportSpecifier(specifier) && (specifier.isTypeOnly || specifier.parent.parent.isTypeOnly));
    const record={name:symbol.name,original:'packages/client/ui-primitives/src/client/'+owner(declaration)};
    if(typeOnly) { types.push(record); continue; }
    const type=checker.getTypeOfSymbolAtLocation(target,declaration);
    const calls=type.getCallSignatures(), constructs=type.getConstructSignatures();
    // A constructable export is a component only when its instances are React class components (render + setState);
    // other classes (SettingsFormModel) are constructed with new.
    const classComponent=constructs.length>0 && ['render','setState'].every(name=>constructs[0].getReturnType().getProperty(name));
    const component=/^[A-Z]/.test(symbol.name) && !/^[A-Z0-9_]+$/.test(symbol.name) && (calls.length>0 || classComponent);
    if(component) {
      const signature=constructs[0] ?? calls[0];
      const parameter=signature.parameters[0];
      const propsType=parameter?checker.getTypeOfSymbol(parameter):undefined;
      record.kind='component';
      Object.assign(record,propsType?propsOf(propsType,new Set(bindingDefaults(functionOf(declaration)).names)):{props:{},native:[]});
      record.defaults=defaultsOf(declaration);
      record.rest=!!functionOf(declaration)?.parameters?.[0]?.name?.elements?.some?.(e=>e.dotDotDotToken);
    } else if(constructs.length>0) {
      record.kind='class';
      Object.assign(record,signatureOf(constructs[0]));
    } else if(calls.length>0) {
      record.kind=/^use[A-Z]/.test(symbol.name)?'hook':'function';
      Object.assign(record,signatureOf(calls[0]));
    } else {
      record.kind='constant';
      record.type=short(text(type));
    }
    values.push(record);
  }
  return {values,types};
}

// ---------------------------------------------------------------------------------------------------------------
// Svelte targets: which props a component accepts.

export function svelteAcceptedProps(file) {
  const source=readFileSync(file,'utf8');
  const instance=[...source.matchAll(/<script(?![^>]*\bmodule\b)[^>]*>([\s\S]*?)<\/script>/g)].map(m=>m[1]).join('\n');
  const whole=/\blet\s+(\w+)\s*=\s*\$props\(\)/.exec(instance);
  if(whole) return {all:true};
  const match=/\blet\s*\{([\s\S]*?)\}\s*=\s*\$props\(\)/.exec(instance);
  if(!match) return {names:[],rest:false};
  const names=[];let rest=false;
  let depth=0,current='';
  for(const char of match[1]+',') {
    if('([{'.includes(char)) depth++;
    if(')]}'.includes(char)) depth--;
    if(char===',' && depth===0) {
      const part=current.trim();current='';
      if(!part) continue;
      if(part.startsWith('...')) { rest=true; continue; }
      names.push(/^(['"]?)([\w$-]+)\1/.exec(part)[2]);
      continue;
    }
    current+=char;
  }
  return {names,rest};
}

// ---------------------------------------------------------------------------------------------------------------
// Usage in the blocked desktop files and parity case counts.

function usageCounts() {
  const gaps=JSON.parse(execFileSync(process.execPath,[join(ROOT,'tools/port-gaps.mjs'),'--files'],{cwd:ROOT,encoding:'utf8',maxBuffer:1<<28}));
  const group=gaps.groups.find(g=>g.key==='ui / requires-adapter / requires component or dependency adapter');
  return import(join(ROOT,'tools/ship-scope.mjs')).then(({scopeOf})=>{
    const scope=JSON.parse(readFileSync(join(ROOT,'inventory/ship-scope.json'),'utf8'));
    const usage={};
    for(const file of group.paths.filter(p=>scopeOf(scope,p)==='desktop')) {
      const source=execFileSync('git',['-C',REFERENCE,'show',REVISION+':'+file],{encoding:'utf8'});
      const tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
      const names=new Set();
      for(const statement of tree.statements) {
        if(!ts.isImportDeclaration(statement) || statement.moduleSpecifier.text!=='@deepseek-ai/dsh-client-ui-primitives/client') continue;
        const clause=statement.importClause;
        if(!clause || clause.isTypeOnly || !clause.namedBindings || !ts.isNamedImports(clause.namedBindings)) continue;
        for(const element of clause.namedBindings.elements) if(!element.isTypeOnly) names.add((element.propertyName ?? element.name).text);
      }
      for(const name of names) usage[name]=(usage[name] ?? 0)+1;
    }
    return usage;
  });
}
function parityCounts(report) {
  const counts={};
  const hooks=['useDismissOnOutsidePointer','useModalLayer','useRowDragPreview','useAnchoredMaxHeight','useCodeHighlighter'];
  for(const file of JSON.parse(readFileSync(report,'utf8')).testResults) {
    for(const result of file.assertionResults) {
      if(result.status!=='passed') continue;
      if(/primitives-hooks-parity/.test(file.name)) { for(const hook of hooks) counts[hook]=(counts[hook] ?? 0)+1; continue; }
      const name=result.title.split(' ')[0];
      counts[name]=(counts[name] ?? 0)+1;
    }
  }
  return counts;
}

// ---------------------------------------------------------------------------------------------------------------
// The table.

// Components the pinned sources place directly under <Tooltip> (its cloned anchor), with their call sites.
function tooltipAnchors() {
  const files=execFileSync('git',['-C',REFERENCE,'grep','-l','<Tooltip',REVISION,'--','*.tsx'],{encoding:'utf8',maxBuffer:1<<26})
    .split('\n').filter(Boolean).map(line=>line.slice(REVISION.length+1)).filter(file=>!/\/tests?\/|\.spec\.|\.test\./.test(file));
  const anchors={};
  for(const file of files) {
    const source=execFileSync('git',['-C',REFERENCE,'show',REVISION+':'+file],{encoding:'utf8',maxBuffer:1<<26});
    const tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
    const visit=node=>{
      if(ts.isJsxElement(node) && node.openingElement.tagName.getText()==='Tooltip') {
        const child=node.children.find(c=>ts.isJsxElement(c) || ts.isJsxSelfClosingElement(c));
        const tag=child && (ts.isJsxElement(child)?child.openingElement:child).tagName.getText();
        if(tag && /^[A-Z]/.test(tag)) (anchors[tag]??=[]).push(file+':'+(tree.getLineAndCharacterOfPosition(node.getStart()).line+1));
      }
      ts.forEachChild(node,visit);
    };
    visit(tree);
  }
  return anchors;
}

export async function build({usage,parity,previous}={}) {
  const anchors=tooltipAnchors();
  const {values,types}=extract();
  const carried=new Map((previous?.exports ?? []).map(e=>[e.export,e]));
  const exports=[];
  for(const value of values) {
    const icon=value.original.endsWith('/icons/index.tsx') || /\/icons\//.test(value.original);
    let target,notes,extra={};
    if(icon) {
      target=named(ported+'icons/index.ts');
      if(value.kind==='component') notes=`Icon component (default export of ${ported}icons/components/${value.name}.svelte).`;
    } else {
      const row=T[value.name];
      if(!row) throw Error('no Svelte target recorded for '+value.name);
      [target,notes,extra={}]=row;
    }
    if(target) {
      if(!existsSync(join(ROOT,target.path))) throw Error('missing Svelte target '+target.path);
      if(target.import==='named' && !target.name) target.name=value.name;
    }
    const kind=extra.kind ?? value.kind;
    const entry={export:value.name,original:value.original,kind,status:target===null?'missing':target.path.startsWith(P)?'ported':'ported-elsewhere'};
    if(target) entry.svelte=target;
    if(value.kind==='component') {
      entry.props=Object.fromEntries(Object.entries(value.props).map(([name,prop])=>[name,{svelte:name,...prop}]));
      if(value.variants) entry.variants=value.variants;
      // Attributes (key) and RefAttributes (ref) are not DOM attributes: key is a Svelte {#each} key, and ref is
      // described on its own.
      const nativeAttributes=value.native.filter(name=>name!=='RefAttributes' && name!=='Attributes');
      if(nativeAttributes.length) entry.restProps={from:nativeAttributes,svelte:'pass through with React names; the port maps them to DOM attributes and listeners (control-dom nativeControlProps)'};
      if(value.native.includes('RefAttributes')) entry.ref=extra.imperative?'imperative handle: see imperative':'ref prop ({current} object or callback) or bind:element';
      const snippets={};
      for(const [name,prop] of Object.entries(value.props)) {
        if(prop.renderable==='node') snippets[name]={kind:'snippet',params:[],accepts:'snippet | string | number | array of these'};
        else if(prop.renderable) snippets[name]={kind:'snippet',params:prop.renderable.params,notes:'React render function returning a node → a snippet taking the same arguments'};
        for(const [path,kindOf] of Object.entries(prop.nestedRenderable ?? {})) {
          snippets[path]=kindOf==='node'?{kind:'snippet',params:[],accepts:'snippet | string | number | array of these'}
            :kindOf.sameAs?{kind:'recursive',sameAs:kindOf.sameAs,notes:`entries here follow the snippet paths under ${kindOf.sameAs}`}
            :{kind:'snippet',params:kindOf.params};
        }
      }
      Object.assign(snippets,SNIPPET_OVERRIDES[value.name]);
      if(value.name==='Tooltip') {
        // Every component used as a Tooltip anchor in the pinned sources. A ui-primitives anchor must accept attach
        // (tools/ui-primitive-adapters.test.mjs); others are listed for the ports of their own packages.
        const componentAnchors={};
        for(const [tag,sites] of Object.entries(anchors).sort()) {
          const primitive=T[tag]?.[0];
          const accepts=primitive?.import==='default' && primitive.path.endsWith('.svelte') ? svelteAcceptedProps(join(ROOT,primitive.path)) : undefined;
          componentAnchors[tag]={sites,...(primitive?{svelte:primitive.path,acceptsAttach:!!accepts && (accepts.all || accepts.names.includes('attach'))}:{package:'not ui-primitives: its port must accept attach'})};
        }
        snippets.children={...snippets.children,componentAnchors};
      }
      if(Object.keys(snippets).length) entry.snippets=snippets;
      if(Object.keys(value.defaults).length) entry.defaults=value.defaults;
      if(target && target.import==='default' && target.path.endsWith('.svelte')) {
        const accepted=svelteAcceptedProps(join(ROOT,target.path));
        const missing=accepted.all||accepted.rest?[]:Object.keys(value.props).filter(name=>!accepted.names.includes(name));
        entry.svelteAccepts=accepted.all?'all props ($props() object)':accepted.rest?'declared props plus rest':'declared props';
        if(missing.length) entry.unsupportedProps=missing;
        // Native children reaching the DOM through the original's attribute spread: renderable when the port
        // renders a children prop.
        if(!value.props.children && value.native.includes('DOMAttributes') && accepted.names?.includes('children')) {
          entry.snippets={children:{kind:'snippet',params:[],accepts:'snippet | string | number | array of these',notes:'native children (the original spreads its attributes onto the element)'},...entry.snippets};
        }
      }
    } else if(value.kind==='hook' || value.kind==='function' || value.kind==='class') {
      entry.original_signature={args:value.args,returns:value.returns};
      if(extra.args) entry.args=extra.args;
      if(extra.returns) entry.returns=extra.returns;
    } else if(value.type) entry.type=value.type;
    if(extra.imperative) entry.imperative=extra.imperative;
    if(notes) entry.notes=notes;
    entry.blockedDesktopUses=usage ? usage[value.name] ?? 0 : carried.get(value.name)?.blockedDesktopUses ?? 0;
    entry.parityCases=parity ? parity[value.name] ?? 0 : carried.get(value.name)?.parityCases ?? 0;
    exports.push(entry);
  }
  const summary={
    valueExports:exports.length,typeExports:types.length,
    ported:exports.filter(e=>e.status==='ported').length,
    portedElsewhere:exports.filter(e=>e.status==='ported-elsewhere').length,
    missing:exports.filter(e=>e.status==='missing').map(e=>e.export),
    components:exports.filter(e=>e.kind==='component').length,
    withParityCases:exports.filter(e=>e.parityCases>0).length,
    unsupportedProps:exports.filter(e=>e.unsupportedProps).map(e=>e.export+': '+e.unsupportedProps.join(', ')),
  };
  return {
    $comment:'Adapter table for converting TSX imports of @deepseek-ai/dsh-client-ui-primitives/client to Svelte 5. Generated by tools/ui-primitive-adapters.mjs from the pinned original (TypeScript checker) and the hand-checked Svelte targets there; do not edit by hand. Tests: tools/ui-primitive-adapters.test.mjs, tools/ui-primitives-parity.test.mjs.',
    revision:REVISION,
    package:'@deepseek-ai/dsh-client-ui-primitives/client',
    conventions:{
      import:'import X from <svelte.path> for import "default"; import {name} from <svelte.path> for "named". Paths are relative to the port root.',
      props:PROP_NOTE+' props[name].svelte is the Svelte prop name (identical for every export today); optional/type/inBranches come from the original declaration (optional: optional or absent in some branch). variants lists, per union branch, its literal discriminants and its required and optional props. restProps: native DOM attributes the original accepts (interfaces named in from); ref: how a React ref maps.',
      snippets:'snippets[path]: a renderable prop or nested member (items[].label, help.content); kind "recursive" marks entries (items[].submenu[]) that follow the paths under sameAs. kind "snippet" with params [] accepts a Svelte snippet without arguments, a string or number, or an array of those (app/src/primitives/Content.svelte); params lists the arguments of a render function. Props not listed there are values: never pass a snippet where the original takes a string (an accessible name, for example).',
      refs:'React refs → {current} objects (popupDomRef()/popupRef() in app/src/primitives/popup-dom.svelte.js) or callback refs; forwardRef components take ref= or bind:element. imperative documents a React ref handle replaced by component exports.',
      hooks:'Hooks → functions in .svelte.js modules called during component initialization. Values React re-read every render are passed as getters (() => value); callbacks are invoked as given, so pass closures that read the current prop (v => onChange(v)). args/returns describe the Svelte form; original_signature the React one.',
      context:'React context providers → setContext in a wrapper component; consumers → getContext at init.',
      portals:'createPortal(node, document.body) → an attachment/action appending the node to <body>. Body portals register with the enclosing portal owner (popup-dom providePortalOwner): Modal onKeyDownCapture receives keys from them, as React delivers portal events through the owner tree.',
      booleanDataAttributes:'React renders data-x={true} as "true"; ports write the string "true" where the original passes a bare boolean.',
      types:'Type-only exports (types[]) have no runtime adapter: drop them from value imports.',
    },
    summary,
    exports,
    types,
    internal:[
      {original:'packages/client/ui-primitives/src/client/ConfigField.tsx',svelte:def(P+'ConfigField.svelte'),notes:'Not in index.ts; used by settings fields. useId → $props.id().'},
      {original:'packages/client/ui-primitives/src/client/MenuRow.tsx',svelte:def(P+'MenuRow.svelte')},
      {original:'packages/client/ui-primitives/src/client/SubmenuPanel.tsx',svelte:def(P+'SubmenuPanel.svelte')},
      {original:'packages/client/ui-primitives/src/client/FoldToggle.tsx',svelte:def(ported+'FoldToggle.svelte')},
      {original:'packages/client/ui-primitives/src/client/ansi.ts',svelte:named(P+'ansi.js'),notes:'Includes anser ansiToJson (anser-json.js).'},
      {original:'packages/client/ui-primitives/src/client/ImagePreview.tsx',svelte:named(projected+'ImagePreview/index.js')},
    ],
  };
}

const serialize=table=>JSON.stringify(table,null,1)+'\n';

if(process.argv[1]===fileURLToPath(import.meta.url)) {
  const args=process.argv.slice(2);
  const previous=existsSync(OUT)?JSON.parse(readFileSync(OUT,'utf8')):undefined;
  const parityAt=args.indexOf('--parity');
  const table=await build({previous,usage:args.includes('--usage')?await usageCounts():undefined,parity:parityAt>=0?parityCounts(args[parityAt+1]):undefined});
  if(args.includes('--check')) {
    const current=existsSync(OUT)?readFileSync(OUT,'utf8'):'';
    if(current!==serialize(table)) { console.error('tools/ui-primitive-adapters.json is out of date: run node tools/ui-primitive-adapters.mjs'); process.exit(1); }
    console.log('up to date');
  } else {
    writeFileSync(OUT,serialize(table));
    console.log(JSON.stringify(table.summary,null,1));
  }
}
