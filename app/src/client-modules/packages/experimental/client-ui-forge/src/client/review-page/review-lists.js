import { toneOf } from "../status.js";
export const REVIEW_FILTERS = ['review-requested', 'authored', 'involved'];
export function scopeRepository(scope) {
    return scope !== null && 'name' in scope ? scope : null;
}
export function sameScope(left, right) {
    if (left === null || right === null)
        return left === right;
    const one = scopeRepository(left);
    const other = scopeRepository(right);
    return left.host === right.host && one?.owner === other?.owner && one?.name === other?.name;
}
export function reviewSections(frame, directOnly, host) {
    if (frame === undefined)
        return [];
    const sections = [];
    for (const filter of REVIEW_FILTERS) {
        const lists = frame.hosts.flatMap((entry) => {
            const list = entry.lists[filter];
            return list === undefined || (host !== null && entry.host !== host) ? [] : [{ host: entry, list }];
        });
        if (lists.length === 0)
            continue;
        let items = null;
        let total = 0;
        let truncated = false;
        let pending = false;
        for (const { host: entry, list } of lists) {
            if (list.items === null) {
                pending ||= list.failure === null;
                continue;
            }
            total += list.total;
            truncated ||= list.total > list.items.length;
            items ??= [];
            for (const summary of list.items) {
                if (filter === 'review-requested' && directOnly && summary.viewerRequest !== null && summary.viewerRequest.team !== null)
                    continue;
                items.push({ summary, forge: entry.forge, host: entry.host });
            }
        }
        items?.sort((left, right) => Date.parse(right.summary.updatedAt) - Date.parse(left.summary.updatedAt));
        sections.push({ filter, items, total, truncated, pending });
    }
    return sections;
}
export function reviewFailures(frame, host) {
    return (frame?.hosts ?? []).flatMap((entry) => {
        if (host !== null && entry.host !== host)
            return [];
        const failure = REVIEW_FILTERS.map(filter => entry.lists[filter]?.failure ?? null).find(found => found !== null);
        return failure === undefined ? [] : [{ forge: entry.forge, host: entry.host, failure, signIn: entry.signIn }];
    });
}
export function reviewSearchKeys(item) {
    const { repository, number } = item.summary.ref;
    return { fuzzy: [item.summary.title, `#${number}`, `${repository.owner}/${repository.name}`, item.summary.author?.login, item.host] };
}
export function reviewRepositories(frame) {
    return mergeRepositories((frame?.hosts ?? []).flatMap(host => Object.values(host.lists).flatMap(list => (list.items ?? []).map(({ ref: { repository } }) => ({ host: host.host, owner: repository.owner, name: repository.name })))));
}
export function reviewListsComplete(frame) {
    return frame !== undefined && !frame.reading
        && frame.hosts.every(host => Object.values(host.lists).every(list => list.items !== null && list.failure === null));
}
function repositoryKey({ host, owner, name }) {
    return `${host}\n${owner}/${name}`.toLowerCase();
}
export function mergeRepositories(...groups) {
    const seen = new Map();
    for (const { host, owner, name } of groups.flat())
        seen.set(repositoryKey({ host, owner, name }), { host, owner, name });
    return [...seen].sort(([left], [right]) => left.localeCompare(right)).map(([, repository]) => repository);
}
export function reviewHint(summary, filter) {
    const { viewerReview, viewerRequest } = summary;
    if (viewerReview?.verdict === 'changes-requested' && viewerRequest !== null) {
        return { key: 'reviewPage.hint.rerequested', params: {}, tone: 'error' };
    }
    if (viewerRequest !== null && viewerRequest.team !== null) {
        return { key: 'reviewPage.hint.team', params: { team: viewerRequest.team }, tone: undefined };
    }
    if (viewerReview?.verdict === 'approved' && viewerReview.reviewedSha === summary.headSha) {
        return { key: 'reviewPage.hint.approvedByYou', params: {}, tone: 'success' };
    }
    if (summary.draft)
        return { key: 'change.state.draft', params: {}, tone: undefined };
    if (filter !== 'authored')
        return undefined;
    if (summary.reviewDecision === 'changes-requested')
        return { key: 'reviewPage.hint.changesRequested', params: {}, tone: 'error' };
    if (summary.reviewDecision === 'approved')
        return { key: 'reviewPage.hint.approved', params: {}, tone: 'success' };
    return undefined;
}
export function summaryTone(summary) {
    return toneOf({ state: 'open', draft: summary.draft, checksRollup: summary.checksRollup, reviewDecision: summary.reviewDecision,
        mergeability: 'unknown' });
}
export function pastedUrl(query) {
    const text = query.trim();
    if (!/^https?:\/\/\S+$/i.test(text))
        return undefined;
    try {
        return new URL(text).href;
    }
    catch (error) {
        void error;
        return undefined;
    }
}
const HTML_IMAGE = /<img\b[^>]*?\bsrc\s*=\s*(["'])([\s\S]*?)\1[^>]*>/gi;
export function descriptionMarkdown(body, images) {
    const markdown = body.replace(HTML_IMAGE, (tag, _quote, source) => {
        const alt = /\balt\s*=\s*(?:"([^"]*)"|'([^']*)')/i.exec(tag);
        const text = (alt?.[1] ?? alt?.[2] ?? '').replace(/[[\]]/g, '');
        return `![${text}](${source})`;
    });
    let replaced = markdown;
    for (const [address, signed] of Object.entries(images))
        replaced = replaced.split(address).join(signed);
    return replaced;
}
