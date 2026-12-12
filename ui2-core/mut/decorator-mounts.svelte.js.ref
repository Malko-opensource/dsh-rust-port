// The decorator render loop of DecoratorPortals (packages/client/ui-conversation/src/client/input/editor/
// DecoratorPortals.tsx), without a framework host: every decorator node's face ({component, props}, see chip-node.js
// decorate) is mounted into the node's host element; identity rides the NodeKey, so text edits around a chip never
// remount it. A face whose props change is updated in place; a removed node's face is unmounted.
import {mount, unmount} from 'svelte';

/**
 * Mount the editor's decorator faces and follow them.
 * @param editor - the bound Lexical editor.
 * @returns the disposer (unmounts every face).
 */
export function mountDecorators(editor) {
  const mounted = new Map();
  const sync = decorators => {
    for (const [key, entry] of mounted) {
      if (!(key in decorators) || editor.getElementByKey(key) !== entry.element || decorators[key]?.component !== entry.face.component) {
        void unmount(entry.instance);
        mounted.delete(key);
      }
    }
    for (const [key, face] of Object.entries(decorators)) {
      const element = editor.getElementByKey(key);
      if (element === null || face === null || typeof face !== 'object' || face.component === undefined) continue;
      const entry = mounted.get(key);
      if (entry !== undefined) {
        if (entry.face !== face) { Object.assign(entry.props, face.props); entry.face = face; }
        continue;
      }
      const props = $state({...face.props});
      mounted.set(key, {element, face, props, instance:mount(face.component, {target:element, props})});
    }
  };
  sync(editor.getDecorators());
  const stop = editor.registerDecoratorListener(sync);
  return () => {
    stop();
    for (const entry of mounted.values()) void unmount(entry.instance);
    mounted.clear();
  };
}
