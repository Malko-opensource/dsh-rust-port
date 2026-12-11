import { isAtOrOutside } from "../contract/group-tree.js";
import { locationCoordinates } from "./common.js";
const NO_TURNS = [];
export class GroupTreeSegments {
    position;
    openings = new Map();
    latestOpening;
    latestStart;
    constructor(position) {
        this.position = position;
    }
    track(previous, next) {
        const before = this.openingTurn(previous);
        const after = this.openingTurn(next);
        if (before === after)
            return;
        if (before !== undefined && this.adjust(before, -1) === 0 && before === this.latestOpening) {
            this.latestOpening = this.lastOpeningTurn();
        }
        if (after !== undefined) {
            this.adjust(after, 1);
            if (this.latestOpening === undefined || after > this.latestOpening)
                this.latestOpening = after;
        }
    }
    inLatest(turn) {
        return turn !== undefined && this.latestStart !== undefined && turn >= this.latestStart;
    }
    settle(turnOrder) {
        const previous = this.latestStart;
        const start = this.latestOpening ?? turnOrder[0];
        if (start === previous)
            return NO_TURNS;
        this.latestStart = start;
        const bounded = previous !== undefined && start !== undefined;
        const low = bounded ? Math.min(previous, start) : Number.NEGATIVE_INFINITY;
        const high = bounded ? Math.max(previous, start) : Number.POSITIVE_INFINITY;
        const changed = [];
        for (const turn of turnOrder.slice(turnOrder.findLastIndex(turn => turn < low) + 1)) {
            if (turn >= high)
                break;
            changed.push(turn);
        }
        return changed;
    }
    openingTurn(node) {
        return node !== undefined && isAtOrOutside(node, this.position) ? locationCoordinates(node.location).turn : undefined;
    }
    lastOpeningTurn() {
        let last;
        for (const turn of this.openings.keys()) {
            if (last === undefined || turn > last)
                last = turn;
        }
        return last;
    }
    adjust(turn, delta) {
        const next = (this.openings.get(turn) ?? 0) + delta;
        if (next > 0)
            this.openings.set(turn, next);
        else
            this.openings.delete(turn);
        return next;
    }
}
