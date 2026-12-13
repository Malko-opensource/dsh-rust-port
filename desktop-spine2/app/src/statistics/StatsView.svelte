<script>
import {untrack} from "svelte";
import Nodes from "../markdown/Nodes.svelte";
import {element,Fragment,svelteControl} from "../markdown/elements.svelte.js";
import Segments from "./SegmentedControl.svelte";
import Toggle from "../primitives/Switch.svelte";
const SegmentedControl=svelteControl(Segments), Switch=svelteControl(Toggle);
import { aggregateTotals, turnContext } from "./stats-aggregate.js";
import { isNumber } from "../client-modules/packages/experimental/client-ui-stats/src/client/stats-usage.js";
import { totalsFromProjections } from "../client-modules/packages/experimental/client-ui-stats/src/client/stats-totals.js";
import css from "../ported/packages/experimental/client-ui-stats/src/client/stats.module.css";
import { COLUMNS, EMPTY_STEP_VIEW, LOAD_OLDER_THRESHOLD, TableButton, TotalsRow, createViewState, defaultTurnOpen, isTimeRunning, totalSpan, turnRows, } from "./table.js";
function prependAnchor(element) {
    const row = element.querySelector('tr[data-turn]');
    if (row === null)
        return null;
    const line = element.getBoundingClientRect().top;
    return { turn: Number(row.dataset.turn), offset: row.getBoundingClientRect().top - line };
}
function keepReadingPosition(element, pending) {
    const added = Math.max(0, element.scrollHeight - pending.height);
    const target = element.scrollTop + added;
    element.scrollTop = Math.min(element.scrollHeight - element.clientHeight, target);
}
function adoptRemembered(adopted, view, setView, preferences) {
    const shown = pickPreferences(view);
    if (samePreferences(preferences, adopted.current)) {
        adopted.current = shown;
        return;
    }
    adopted.current = preferences;
    setView(current => ({ ...current, ...pickPreferences(preferences) }));
}
function samePreferences(left, right) {
    const keys = Object.keys(left);
    return keys.every(key => left[key] === right[key]);
}
function pickPreferences(preferences) {
    return {
        mode: preferences.mode,
        showTotals: preferences.showTotals,
        showEvents: preferences.showEvents,
        showContextDelta: preferences.showContextDelta,
        contextMode: preferences.contextMode,
    };
}
let { useStats, usePreferences, setPreferences, t, loadOlder, consumeOlder, loadImage, useProjection, cancel, }=$props();
const snapshot=$derived(useStats(value => value));
const preferences=$derived(usePreferences(value => value));
let view=$state.raw(untrack(()=>(() => ({
        ...createViewState(), ...pickPreferences(preferences),
    }))()));
const setView=next=>{view=typeof next==="function"?next(view):next;};
const adopted={current:untrack(()=>preferences)};
$effect.pre(()=>{ const stored=preferences,current=view; untrack(()=>adoptRemembered(adopted,current,setView,stored)); });
let now=$state.raw(untrack(()=>(() => Date.now())()));
const setNow=next=>{now=typeof next==="function"?next(now):next;};
let exhausted=$state.raw(untrack(()=>false));
const setExhausted=next=>{exhausted=typeof next==="function"?next(exhausted):next;};
const filled={current:untrack(()=>0)};
const followOlder={current:untrack(()=>false)};
const readerInput={current:untrack(()=>false)};
let loadFailed=$state.raw(untrack(()=>false));
const setLoadFailed=next=>{loadFailed=typeof next==="function"?next(loadFailed):next;};
let visibleTurns=$state.raw(untrack(()=>(() => new Set())()));
const setVisibleTurns=next=>{visibleTurns=typeof next==="function"?next(visibleTurns):next;};
const scrollRef={current:untrack(()=>null)};
const loadingRef={current:untrack(()=>false)};
const pendingPrepend={current:untrack(()=>null)};
const initialized={current:untrack(()=>false)};
const turns=$derived(snapshot.turns);
const firstTurn=$derived(turns[0]?.turn ?? null);
const latestTurn=$derived(turns.at(-1)?.turn ?? null);
const isTurnOpen = (turnNumber) => view.openTurns[turnNumber] ?? defaultTurnOpen(view.mode, turnNumber, latestTurn);
const allOpen=$derived(turns.length > 0 && turns.every(turn => isTurnOpen(turn.turn)));
const hasRunning=$derived(turns.some(turn => isTimeRunning(turn) || turn.steps.some(step => isTimeRunning(step))));
const _dependency0=$derived(hasRunning);
$effect(()=>{const values=[_dependency0];return untrack(()=>((hasRunning)=>(() => {
        if (!hasRunning)
            return undefined;
        setNow(Date.now());
        const timer = setInterval(() => { setNow(Date.now()); }, 1000);
        return () => { clearInterval(timer); };
    })())(...values));});
const _dependency1=$derived(cancel);
$effect(()=>{const values=[_dependency1];return untrack(()=>((cancel)=>(() => () => { cancel(); })())(...values));});
const projectionStats=$derived(useProjection('sessionStats'));
const projectionUsage=$derived(useProjection('tokenUsage'));
const fullTotals=$derived(view.showTotals ? totalsFromProjections(projectionStats, projectionUsage) : null);
const totals=$derived(fullTotals ?? (view.showTotals && turns.length > 0 ? aggregateTotals(turns) : null));
const turnDeltas=$derived.by(()=>{const turnDeltas = new Map();if (view.showContextDelta) {
        let previous = null;
        for (const turn of turns) {
            const value = turnContext(turn, view.contextMode);
            if (isNumber(previous) && isNumber(value) && value !== previous)
                turnDeltas.set(turn.turn, value - previous);
            if (isNumber(value))
                previous = value;
        }
    }return turnDeltas;});
const scaleTurns=$derived(visibleTurns.size === 0 ? turns : turns.filter(turn => visibleTurns.has(turn.turn)));
const turnScale=$derived(scaleTurns.reduce((max, turn) => {
        const span = totalSpan(turn, now);
        return span !== null && span > max ? span : max;
    }, 0));
const toggleTurn = (turnNumber) => {
        setView((current) => {
            const open = current.openTurns[turnNumber]
                ?? defaultTurnOpen(current.mode, turnNumber, latestTurn);
            return { ...current, openTurns: { ...current.openTurns, [turnNumber]: !open } };
        });
    };
const toggleAllTurns = () => {
        const mode = allOpen ? 'none' : 'all';
        adopted.current = { ...adopted.current, mode };
        setPreferences({ mode });
        setView(current => ({ ...current, openTurns: {}, mode }));
    };
const choose = (patch) => {
        adopted.current = { ...adopted.current, ...patch };
        setPreferences(patch);
        setView(current => ({ ...current, ...patch }));
    };
const toggleStepDetail = (turnNumber, stepNumber) => {
        setView((current) => {
            const state = current.stepViews[turnNumber] ?? EMPTY_STEP_VIEW;
            const open = { ...(state.open ?? {}) };
            open[stepNumber] = open[stepNumber] !== true;
            return {
                ...current,
                stepViews: { ...current.stepViews, [turnNumber]: { ...state, open } },
            };
        });
    };
const patchStepView = (turnNumber, patch) => {
        setView((current) => {
            const state = current.stepViews[turnNumber] ?? EMPTY_STEP_VIEW;
            return {
                ...current,
                stepViews: { ...current.stepViews, [turnNumber]: { ...state, ...patch } },
            };
        });
    };
const requestOlder = async () => {
        if (loadingRef.current || exhausted || turns.length === 0)
            return;
        const element = scrollRef.current;
        if (element === null)
            return;
        loadingRef.current = true;
        setLoadFailed(false);
        const before = {
            height: element.scrollHeight,
            top: element.scrollTop,
            firstTurn,
            anchor: prependAnchor(element),
        };
        let result;
        try {
            result = await loadOlder();
        }
        catch {
            loadingRef.current = false;
            setLoadFailed(true);
            return;
        }
        if (result === 'prepared') {
            const published = consumeOlder();
            pendingPrepend.current = published ? before : null;
            followOlder.current = published;
        }
        else if (result === 'exhausted') {
            pendingPrepend.current = null;
            setExhausted(true);
        }
        else {
            pendingPrepend.current = null;
        }
        loadingRef.current = false;
    };
$effect(()=>{void rendered;const values=[];return untrack(()=>(()=>(() => {
        const element = scrollRef.current;
        if (element === null)
            return;
        if (!initialized.current && turns.length > 0 && element.clientHeight > 0) {
            initialized.current = true;
            element.scrollTop = element.scrollHeight;
        }
        const pending = pendingPrepend.current;
        if (pending === null) {
            const short = element.clientHeight > 0 && element.scrollHeight <= element.clientHeight;
            if (!exhausted && turns.length > 0 && short && element.scrollHeight > filled.current) {
                filled.current = element.scrollHeight;
                void requestOlder();
                return;
            }
            const follow = followOlder.current && readerInput.current;
            readerInput.current = false;
            if (!exhausted && follow && element.scrollTop <= LOAD_OLDER_THRESHOLD)
                void requestOlder();
            else
                followOlder.current = false;
            return;
        }
        if (firstTurn === pending.firstTurn)
            return;
        pendingPrepend.current = null;
        keepReadingPosition(element, pending);
    })())(...values));});
const _dependency2=$derived(turns.length);
$effect(()=>{const values=[_dependency2];return untrack(()=>((_unused3)=>(() => {
        const element = scrollRef.current;
        if (element === null || typeof IntersectionObserver === 'undefined')
            return undefined;
        const visible = new Set();
        const observer = new IntersectionObserver((entries) => {
            let changed = false;
            for (const entry of entries) {
                const turn = Number(entry.target.dataset.turn);
                const had = visible.has(turn);
                if (entry.isIntersecting)
                    visible.add(turn);
                else
                    visible.delete(turn);
                if (had !== visible.has(turn))
                    changed = true;
            }
            if (changed)
                setVisibleTurns(new Set(visible));
        }, { root: element });
        for (const row of element.querySelectorAll('tr[data-turn]'))
            observer.observe(row);
        return () => { observer.disconnect(); };
    })())(...values));});
const handleScroll = (event) => {
        readerInput.current = true;
        if (event.currentTarget.scrollTop > LOAD_OLDER_THRESHOLD)
            return;
        void requestOlder();
    };
const handleWheel = (event) => {
        if (event.deltaY >= 0)
            return;
        if (event.currentTarget.scrollTop > LOAD_OLDER_THRESHOLD)
            return;
        readerInput.current = true;
        void requestOlder();
    };
const rendered=$derived((element("div", { className: css.root, "data-conversation-composer-overlay": "" },
        element("div", { ref: scrollRef, className: css.scroll, role: "region", "aria-label": t('view.stats'), tabIndex: 0, onScroll: handleScroll, onWheel: handleWheel },
            loadFailed && turns.length > 0 ? (element("div", { className: css.older, role: "group", "aria-label": t('loadOlder.failed') },
                element("button", { type: "button", className: css.button, onClick: () => { void requestOlder(); } }, t('loadOlder.failed')))) : null,
            turns.length === 0 ? (element("div", { className: css.empty }, t('empty'))) : (element("table", { className: css.table, "aria-label": t('view.stats') },
                element("colgroup", null,
                    element("col", null),
                    element("col", null),
                    element("col", null),
                    COLUMNS.map(name => element("col", { key: name })),
                    element("col", null)),
                element("thead", null,
                    element("tr", null,
                        element("th", { className: css.thLeft, title: t('column.scope.title') }, t('column.scope')),
                        element("th", { className: css.thLeft, title: t('column.prompt.title') }, t('column.prompt')),
                        element("th", { className: css.thLeft, title: t('column.did.title') }, t('column.did')),
                        COLUMNS.map(name => (element("th", { key: name, className: css.th, title: t(`column.${name}.title`) }, t(`column.${name}`)))),
                        element("th", { className: css.th, title: t('column.time.title') }, t('column.time')))),
                element("tbody", null, turns.flatMap(turn => turnRows({
                    turn,
                    t,
                    loadImage,
                    now,
                    open: isTurnOpen(turn.turn),
                    state: view.stepViews[turn.turn] ?? EMPTY_STEP_VIEW,
                    turnScale,
                    contextMode: view.contextMode,
                    showEvents: view.showEvents,
                    showContextDelta: view.showContextDelta,
                    contextDelta: view.showContextDelta ? turnDeltas.get(turn.turn) ?? null : null,
                    onToggle: () => { toggleTurn(turn.turn); },
                    onToggleDetail: (stepNumber) => { toggleStepDetail(turn.turn, stepNumber); },
                    onControl: (patch) => { patchStepView(turn.turn, patch); },
                }))),
                totals === null ? null : (element("tfoot", null,
                    element(TotalsRow, { totals: totals, full: fullTotals !== null, t: t, now: now })))))),
        element("div", { className: css.toolbar },
            element("div", { className: css.controls },
                element("span", { className: css.controlLabel }, t('table.showTotals')),
                element(Switch, { checked: view.showTotals, onChange: (next) => { choose({ showTotals: next }); }, label: t('table.showTotals') }),
                element("span", { className: css.controlLabel }, t('event.show')),
                element(Switch, { checked: view.showEvents, onChange: (next) => { choose({ showEvents: next }); }, label: t('event.show') }),
                element("span", { className: css.controlLabel }, t('context.delta.show')),
                element(Switch, { checked: view.showContextDelta, onChange: (next) => { choose({ showContextDelta: next }); }, label: t('context.delta.show'), title: t('context.delta.title') }),
                element("span", { className: css.controlLabel }, t('contextMode.label')),
                element(SegmentedControl, { id: "stats-context-mode", value: view.contextMode, options: [
                        { value: 'latest', label: t('contextMode.latest'), title: t('contextMode.latest.title') },
                        { value: 'cumulative', label: t('contextMode.cumulative'), title: t('contextMode.cumulative.title') },
                    ], onChange: (next) => { choose({ contextMode: next }); }, label: t('contextMode.label'), className: css.contextMode })),
            element(TableButton, { caption: allOpen ? t('collapse.all') : t('expand.all'), enabled: turns.length > 0, onClick: toggleAllTurns })))));
</script>
<Nodes node={rendered} />
