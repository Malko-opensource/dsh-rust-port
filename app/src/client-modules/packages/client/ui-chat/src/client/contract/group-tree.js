const DEPTH = { exchange: 0, input: 1, turn: 2, process: 3 };
export function isAtOrOutside(node, position) {
    return node.groupTree !== undefined && DEPTH[node.groupTree] <= DEPTH[position];
}
