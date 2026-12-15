export class SessionLogGroups {
    turn;
    step;
    append(row, event) {
        switch (event.type) {
            case 'turn/start':
                this.step = undefined;
                this.turn = { ...row, disclosure: 'open' };
                return this.turn;
            case 'step/start':
                this.step = { ...this.child(row, this.turn), disclosure: 'open' };
                return this.step;
            case 'step/end': {
                const result = this.child(row, this.step ?? this.turn);
                this.step = undefined;
                return result;
            }
            case 'turn/end': {
                const result = this.child(row, this.turn);
                this.step = undefined;
                this.turn = undefined;
                return result;
            }
            default:
                return this.child(row, this.step ?? this.turn);
        }
    }
    child(row, parent) {
        return parent === undefined ? row : { ...row, parent: parent.key, depth: parent.depth + 1 };
    }
}
