// Port of the client half of packages/client/ui-tool @841f76d (src/client/apply.ts, index.ts): the Tool call tree
// registered as the `tool-call` Chat node, its keyed atomic `tool.call.toolview` dispatch, and the built-in atomic
// Tool views. Package '@deepseek-ai/dsh-client-ui-tool' (client entry). Same registrations as the original:
// - 'conversation.chat.node' key 'tool-call', locale 'conversation', children {'tool.call.toolview': keyed, session},
//   inject = toolFileInject(ctx)(sessionId) plus hooks.hostInfo (the Remote face's Host facts, re-read on
//   'connection/reset');
// - the atomic Tool views as plugins, in the original order: bash, read, read_image, office, file mutation, search,
//   source code, web, todo, details, ask-user-question.
// The Svelte components live beside this file (ToolCallTree.svelte, components/, toolviews/, tree/); the non-React
// models are the generated client-modules copies of src/client/tool/models (checked equal to the original).
import ToolCallTree from './ToolCallTree.svelte';
import {toolFileInject} from '../client-modules/packages/client/ui-tool/src/client/tool/file-menu.js';
import {CONVERSATION_NS as NS} from '../ported/packages/client/ui-tool/src/client/locale.ts';
import {askQuestionToolview} from './toolviews/ask-question-row.js';
import {bashToolviewSample} from './toolviews/bash-sample.js';
import {fileMutationToolview} from './toolviews/file-mutation-row.js';
import {readToolview} from './toolviews/read-row.js';
import {readImageToolview} from './toolviews/read-image-row.js';
import {officeToolview} from './toolviews/office-row.js';
import {searchToolview} from './toolviews/search-row.js';
import {sourceCodeToolview} from './toolviews/source-code-row.js';
import {detailsToolview} from './toolviews/details-row.js';
import {todoToolview} from './toolviews/todo-row.js';
import {webToolview} from './toolviews/web-row.js';

export const name = '@deepseek-ai/dsh-client-ui-tool';

/** Required services: Slots, live Session paths, and the Remote face carrying the Host home used for POSIX `~`. */
export const inject = ['slots', 'remote', 'sessions'];

/**
 * Mount the whole-Tool renderers and built-in atomic Tool registrations.
 * @param ctx - Client root context.
 */
export function apply(ctx) {
  const hostInfo = {
    getSnapshot:() => ctx.remote.$host,
    subscribe:listener => ctx.on('connection/reset', listener),
  };
  const fileInject = toolFileInject(ctx);
  const toolInject = sessionId => ({...fileInject(sessionId), hooks:{hostInfo}});
  ctx.slots.inject('conversation.chat.node', () => ctx.slots.register({
    name:'conversation.chat.node',
    key:'tool-call',
    locale:NS,
    children:{
      'tool.call.toolview':{kind:'keyed', scope:'session'},
    },
    inject:toolInject,
  }, ToolCallTree));

  ctx.plugin(bashToolviewSample);
  ctx.plugin(readToolview);
  ctx.plugin(readImageToolview);
  ctx.plugin(officeToolview);
  ctx.plugin(fileMutationToolview);
  ctx.plugin(searchToolview);
  ctx.plugin(sourceCodeToolview);
  ctx.plugin(webToolview);
  ctx.plugin(todoToolview);
  ctx.plugin(detailsToolview);
  ctx.plugin(askQuestionToolview);
}

export {ToolCallTree};
