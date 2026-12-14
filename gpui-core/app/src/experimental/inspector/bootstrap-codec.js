// Port of parseInspectorClientBootstrap (packages/experimental/inspector/src/shared/bridge/control-codec.ts:94-139 at
// 841f76d) with its private `natural` check: exact keys, an absolute ws:// endpoint on 127.0.0.1, a 1..256 character
// subprotocol, positive safe-integer resource limits, and reconnectMaxMs >= reconnectBaseMs. Error messages are verbatim.
import { exactObject } from '../../client-modules/packages/experimental/inspector/src/shared/validation.js';

const BOOTSTRAP_KEYS = [
  'endpoint', 'protocol', 'maxQueuedRecords', 'maxQueuedBytes', 'maxRecordsPerFrame', 'maxFrameBytes',
  'reconnectBaseMs', 'reconnectMaxMs', 'queryTimeoutMs', 'maxRuntimeObjectsPerSession',
  'maxRuntimePropertiesPerResult', 'maxCordisNodes', 'maxClientSourceBytes',
];

function natural(value, label, zero = false) {
  if (!Number.isSafeInteger(value) || value < (zero ? 0 : 1)) {
    throw new Error(`inspector protocol: ${label} must be ${zero ? 'a non-negative' : 'a positive'} safe integer`);
  }
  return value;
}

/**
 * Decode bootstrap data injected into the browser global or served by the bootstrap route.
 * @param value - Untrusted bootstrap value.
 * @returns The validated Client bootstrap.
 * @throws Error naming the first violated rule (same text as the original).
 */
export function parseInspectorClientBootstrap(value) {
  const record = exactObject(value, BOOTSTRAP_KEYS, 'Client bootstrap');
  if (typeof record.endpoint !== 'string' || typeof record.protocol !== 'string') {
    throw new Error('inspector protocol: Client bootstrap endpoint and protocol must be strings');
  }
  let endpoint;
  try {
    endpoint = new URL(record.endpoint);
  } catch {
    throw new Error('inspector protocol: Client bootstrap endpoint must be an absolute URL');
  }
  if (endpoint.protocol !== 'ws:' || endpoint.hostname !== '127.0.0.1') {
    throw new Error('inspector protocol: Client bootstrap endpoint must use ws on 127.0.0.1');
  }
  if (record.protocol.length === 0 || record.protocol.length > 256) {
    throw new Error('inspector protocol: Client bootstrap protocol must contain 1 to 256 characters');
  }
  const bootstrap = {
    endpoint: record.endpoint,
    protocol: record.protocol,
    maxQueuedRecords: natural(record.maxQueuedRecords, 'maxQueuedRecords'),
    maxQueuedBytes: natural(record.maxQueuedBytes, 'maxQueuedBytes'),
    maxRecordsPerFrame: natural(record.maxRecordsPerFrame, 'maxRecordsPerFrame'),
    maxFrameBytes: natural(record.maxFrameBytes, 'maxFrameBytes'),
    reconnectBaseMs: natural(record.reconnectBaseMs, 'reconnectBaseMs'),
    reconnectMaxMs: natural(record.reconnectMaxMs, 'reconnectMaxMs'),
    queryTimeoutMs: natural(record.queryTimeoutMs, 'queryTimeoutMs'),
    maxRuntimeObjectsPerSession: natural(record.maxRuntimeObjectsPerSession, 'maxRuntimeObjectsPerSession'),
    maxRuntimePropertiesPerResult: natural(record.maxRuntimePropertiesPerResult, 'maxRuntimePropertiesPerResult'),
    maxClientSourceBytes: natural(record.maxClientSourceBytes, 'maxClientSourceBytes'),
    maxCordisNodes: natural(record.maxCordisNodes, 'maxCordisNodes'),
  };
  if (bootstrap.reconnectMaxMs < bootstrap.reconnectBaseMs) {
    throw new Error('inspector protocol: reconnectMaxMs must be at least reconnectBaseMs');
  }
  return bootstrap;
}
