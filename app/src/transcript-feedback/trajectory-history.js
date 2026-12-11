import {inspectRequestPrompt} from '../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js';
import {registerTrajectoryCompactionDefinitions} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-compaction-definition.js';
import {registerTrajectoryMessageDefinitions} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-message-definitions.js';
import {registerTrajectoryRequestHeaderDefinition} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-request-header-definition.js';
import {trajectoryViewDefinition} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-snapshot-builder.js';
import {registerTrajectoryToolDefinition} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-tool-definition.js';
import {projectHistory} from '../transcript-prompts/history.js';
import {inspectSystemPrompt} from '../transcript-prompts/inspection.js';
import {registerTrajectoryAssistantDefinition} from './trajectory-assistant.js';

export function trajectoryHistory() {
  const definitions = [];
  const context = {uiConversation: {
    events: {register: definition => definitions.push(definition)},
    inspectSystemPrompt,
    inspectRequestPrompt,
  }};
  registerTrajectoryMessageDefinitions(context);
  registerTrajectoryRequestHeaderDefinition(context);
  registerTrajectoryAssistantDefinition(context);
  registerTrajectoryToolDefinition(context);
  registerTrajectoryCompactionDefinitions(context);
  return projectHistory(definitions, trajectoryViewDefinition);
}

export function focusedAssistantRequest(snapshot, focus) {
  return focus && snapshot?.requests.find(request =>
    request.purpose === 'assistant' && request.turn === focus.turn && request.step === focus.step);
}
