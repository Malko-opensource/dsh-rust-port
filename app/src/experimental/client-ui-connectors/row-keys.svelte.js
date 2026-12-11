// Port of `useRowKeys` in client-ui-connectors/src/client/ServerDetail.tsx: keys that stay with the rows of an editable
// list while rows are added or removed. `add` and `remove` change the list and its keys together.
export function createRowKeys(initialLength) {
  let state = $state.raw({ next: initialLength, keys: Array.from({ length: initialLength }, (_, index) => index) });
  return {
    get keys() { return state.keys; },
    add(rows, row, onChange) {
      state = { next: state.next + 1, keys: [...state.keys, state.next] };
      onChange([...rows, row]);
    },
    remove(rows, index, onChange) {
      state = { next: state.next, keys: state.keys.filter((_, at) => at !== index) };
      onChange(rows.filter((_, at) => at !== index));
    },
  };
}
