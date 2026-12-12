import ts from 'typescript';

export const hostStreamSources = [
  'packages/api/gateway/src/index.ts',
  'packages/api/gateway/src/stream-protocol.ts',
  'packages/api/remotes/src/index.ts',
  'packages/api/remotes/src/remote-events.ts',
  'packages/api/workspace-controller/src/index.ts',
  'packages/client/connection/src/client/index.ts',
  'packages/client/connection/src/client/rpc.ts',
  'packages/api/gateway/src/client/index.ts',
];
export const hostStreamTarget = 'runtime/src/host_stream/contract.rs';

export function hostStreamContract(sources) {
  const [gateway, protocol, remotes, events, workspace, connection, rpc, client] =
    hostStreamSources.map(path => sources.get(path).toString());
  const require = (ok, name) => { if (!ok) throw Error('Unsupported Host stream ' + name); };
  const capture = (source, pattern) => {
    const match = pattern.exec(source);
    require(match, pattern.source);
    return match[1];
  };
  const keep = (source, ...fragments) => {
    for (const fragment of fragments) require(source.includes(fragment), fragment);
  };
  keep(connection, 'transport?.rpc ?? createWebConnectionRpc');
  keep(rpc, 'assertTarget(channel, endpoint)', "channel !== '/api'", 'return openStream(endpoint, payload, signal, uplink)');
  keep(client, "connection.rpc.open?.('/api', endpoint, payload, signal, uplink)",
    'if (connection.rpc.open === undefined) this.streams.start()');
  keep(remotes, "export const inject = ['typertGateway']", 'registerRemoteEvents(remoteEventSource(ctx), { home: homedir() })',
    'API_REMOTE_FORWARDED_EVENTS.map', 'args: assertJsonArgs(event, args)');
  keep(gateway, 'releaseUplink(uplink)', 'requireInteractions(peer, endpoint)', 'Reflect.ownKeys(payload.args).length !== 0',
    'AbortSignal.any([signal, registration.lifetime.signal, peer.signal])', 'let clientId = randomUUID()',
    'this.remoteEventClients.set(clientId, client)', 'yield { ...REMOTE_EVENT_STREAM_READY, clientId, host: registration.host }',
    'yield* client.queue.iterate(lifetime)', 'this.removeRemoteEventClient(client)', 'event: frame.event', 'args: frame.args',
    'if (!client.answers)', 'client.queue.push(wire)', 'this.frames.size > 0 && !signal.aborted',
    'segments.length !== 2', 'args fields do not match the descriptor:', 'active Service ${JSON.stringify(descriptor.service)} is unavailable');
  keep(workspace, "@Remote({ mode: 'stream' })\n  async *follow(signal: AbortSignal)", 'for await (const frame of this.feed.follow(signal))');
  const service = /super\(ctx, '([^']+)', \{ namespace: '([^']+)' \}\)/.exec(workspace);
  require(service, 'workspace service');
  const ast = ts.createSourceFile('remote-events.ts', events, ts.ScriptTarget.Latest, true);
  const declaration = ast.statements.filter(ts.isVariableStatement)
    .flatMap(s => [...s.declarationList.declarations]).find(d => d.name.getText(ast) === 'API_REMOTE_FORWARDED_EVENTS');
  let array = declaration?.initializer;
  while (array && (ts.isAsExpression(array) || ts.isSatisfiesExpression(array) || ts.isParenthesizedExpression(array))) {
    array = array.expression;
  }
  require(array && ts.isArrayLiteralExpression(array) && array.elements.length, 'event allowlist');
  const entries = array.elements.map(entry => {
    require(ts.isObjectLiteralExpression(entry) && entry.properties.every(p => ts.isPropertyAssignment(p)), 'event entry');
    function value(key) {
      const fields = entry.properties.filter(p => p.name.getText(ast) === key);
      require(fields.length === 1 && ts.isStringLiteral(fields[0].initializer), 'event ' + key);
      return fields[0].initializer.text;
    }
    const name = value('event'), mode = value('mode');
    require(/^(emit|waterfall)$/.test(mode) && /^[\w/-]+$/.test(name), 'event allowlist');
    return {name, mode};
  });
  require(new Set(entries.map(e => e.name)).size === entries.length, 'duplicate event');
  const constant = (name, value) => 'pub(super) const ' + name + ': &str = ' + JSON.stringify(value) + ';';
  const output = [
    '// Generated from the pinned Host Gateway, remotes, workspace and ClientConnection sources.',
    constant('EVENTS', capture(protocol, /REMOTE_EVENT_STREAM_ENDPOINT = '([^']+)'/)),
    constant('READY', capture(protocol, /REMOTE_EVENT_STREAM_READY = \{ type: '([^']+)'/)),
    constant('EMIT', capture(gateway, /const wire: RemoteEventEmitFrame = \{\s*type: '([^']+)'/)),
    constant('FOLLOW', service[2] + '/follow'),
    constant('WORKSPACE_SERVICE', service[1]),
    constant('EVENT_ARGUMENTS', capture(gateway, /'gateway\/arguments-invalid',\s*REMOTE_EVENT_STREAM_ENDPOINT,\s*'([^']+)'/)),
    constant('SOURCE_UNAVAILABLE', capture(gateway, /'gateway\/service-unavailable',\s*REMOTE_EVENT_STREAM_ENDPOINT,\s*'([^']+)'/)),
    constant('METHOD_UNAVAILABLE', capture(gateway, /if \(candidates\.length === 0\) \{\s*throw new TypertGatewayError\('gateway\/invocation-unavailable', endpoint, '([^']+)'/)),
    constant('BAD_PAYLOAD', capture(gateway, /throw new Error\('(Remote payload [^']+)'\)/)),
    constant('PEER_DISPOSED', capture(gateway, /'gateway\/peer-disposed', endpoint, '([^']+)'/)),
    'pub(super) const EMIT_EVENTS: &[&str] = &[',
    ...entries.filter(e => e.mode === 'emit').map(e => '    ' + JSON.stringify(e.name) + ','),
    '];', '',
  ];
  return output.join('\n');
}
