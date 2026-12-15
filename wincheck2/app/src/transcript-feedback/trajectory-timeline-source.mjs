import ts from 'typescript';
import {browserDeclarations} from '../../../tools/browser-declarations.mjs';

export const trajectoryTimelineSource = 'packages/client/ui-trajectory/src/client/TrajectoryTimeline.tsx';
export const trajectoryTimelineTarget = 'app/src/transcript-feedback/trajectory-timeline-controls.js';

// Preserve the original event closures and effects. The Svelte view owns the
// component state, refs, effect ordering and native wheel listener.
export function trajectoryTimelineControls(raw) {
  const tree = ts.createSourceFile(trajectoryTimelineSource, String(raw), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  function variables(statements) {
    return new Map(statements.filter(ts.isVariableStatement).flatMap(s =>
      s.declarationList.declarations.length === 1 ? [[s.declarationList.declarations[0].name.getText(tree),s]] : []));
  }
  const component = variables(tree.statements).get('TrajectoryTimeline')?.declarationList.declarations[0].initializer;
  const body = component && ts.isCallExpression(component) && component.expression.getText(tree) === 'memo' &&
    ts.isFunctionExpression(component.arguments[0]) && component.arguments[0].body;
  if (!body || tree.parseDiagnostics.length) throw Error('TrajectoryTimeline component changed');
  const bindings = variables(body.statements);
  const effects = body.statements.filter(ts.isExpressionStatement).map(s => s.expression)
    .filter(e => ts.isCallExpression(e) && e.expression.getText(tree) === 'useEffect');
  function effect(dependencies) {
    const matches = effects.filter(e => ts.isArrayLiteralExpression(e.arguments[1]) &&
      e.arguments[1].elements.map(item => item.getText(tree)).join(',') === dependencies);
    const callback = matches.length === 1 && matches[0].arguments[0];
    if (!callback || !ts.isArrowFunction(callback) || !ts.isBlock(callback.body)) throw Error('Timeline effect changed: ' + dependencies);
    return callback.body;
  }
  function statements(names) {
    return names.map(name => {
      const statement = bindings.get(name);
      if (!statement) throw Error('Missing TrajectoryTimeline binding: ' + name);
      return statement.getText(tree);
    }).join('\n');
  }

  const domain = ['fullDuration','viewportDuration','viewportStart','domainDuration','domainStart','showsEarlierBoundary'];
  const gestures = ['onPointerDown','onPointerMove','onPointerEnd','onPointerCancel','onKeyDown'];
  const wheel = variables(effect('domainDuration,domainStart,fullDuration,mode,model').statements).get('onWheel');
  if (!wheel) throw Error('Missing native timeline wheel handler');
  const wrapper = [
    'function timelineDomain(model,viewport,hasEarlierRecords) {',statements(domain),
    'return {fullDuration,domainDuration,domainStart,showsEarlierBoundary}; }',
    'function timelineGestures({model,mode,range,viewport,domainStart,domainDuration,fullDuration,',
    'dragRef,panRef,trackRef,setHover,setDraft,setPanning,setViewport,setAnimateViewport,onRecordSelect,onRecordFocus,onRangeChange}) {',
    wheel.getText(tree), 'if (model === null) return {onWheel};',
    statements(['minimumSelectionDuration','fractionAt','recordIndexAt','commit',...gestures]),
    'return {onWheel,' + gestures.join(',') + '}; }',
    'function reconcileRange(model,range,onRangeChange) ' + effect('model,onRangeChange,range').getText(tree),
    'function reconcileModel(model,setViewport,setAnimateViewport) ' + effect('model').getText(tree),
    'function revealSelection(model,selectedIndex,setViewport,setAnimateViewport) ' + effect('model,selectedIndex').getText(tree),
  ].join('\n');
  const projected = ts.createSourceFile(trajectoryTimelineSource, tree.text + '\n' + wrapper, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const exported = ['TIMELINE_TOOLTIP_DELAY_MS','timelineRecordDetail','timelineTooltipLabel','rangeFraction',
    'timelineDomain','timelineGestures','reconcileRange','reconcileModel','revealSelection'];
  return browserDeclarations(projected, {
    declarations:[...exported,'MINIMUM_DRAG_PX','MINIMUM_ZOOM_OPERATIONS','EDGE_PAN_ZONE_FRACTION','EDGE_PAN_STEP_FRACTION',
      'MAXIMUM_EDGE_PAN_PX','assistantTimingDetail','timelineKindLabel','formatRecordedTime','orderedRange','clampFraction','centeredRange'],
    exports:exported,
    imports:{'./timeline.ts':['formatTimelineOffset']},
    specifiers:{'./timeline.ts':'../client-modules/packages/client/ui-trajectory/src/client/timeline.js'},
  });
}
