import {ConversationNodeAssembler} from '../client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js';
import {ConversationEventRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js';
import {ConversationViewRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/view-registry.js';
import {registerStatsDefinitions} from './stats-definition.js';
import {registerStatsConversationView} from './stats-snapshot-builder.js';

export function statisticsAssemblers(scope) {
  const events = new ConversationEventRegistry(scope), views = new ConversationViewRegistry(scope);
  const disposers = [];
  const own = registry => ({register(value) { disposers.push(registry.register(value)); }});
  const registration = {uiConversation:{events:own(events),views:own(views)}};
  const dispose = () => { for (const stop of disposers.splice(0).reverse()) stop(); };
  try {
    registerStatsDefinitions(registration);
    registerStatsConversationView(registration);
    return {create:() => new ConversationNodeAssembler(events,views),dispose};
  } catch (error) {
    dispose();
    throw error;
  }
}
export function createStatisticsAssembler(scope) {
  return statisticsAssemblers(scope).create();
}
