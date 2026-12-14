import { remoteFailure } from './remote-failure.js';
import { invoke } from '@tauri-apps/api/core';

function fromUnits(units) {
  let result = '';
  for (let i = 0; i < units.length; i += 8192) {
    result += String.fromCharCode(...units.slice(i, i + 8192));
  }
  return result;
}
const toUnits = value => Array.from({ length: value.length }, (_, i) => value.charCodeAt(i));

export async function pickDirectory() {
  const path = await invoke('pick_directory');
  return path === null || !Array.isArray(path) ? path : fromUnits(path);
}

export async function browseDirectory(path) {
  const reply = await invoke('pick_directory', { browsePath: toUnits(path) });
  const listing = reply?.browse;
  if (!listing) throw Error('Folder browser is unavailable');
  return {
    path: fromUnits(listing.path),
    parent: listing.parent === null ? null : fromUnits(listing.parent),
    folders: listing.folders.map(folder => ({
      name: fromUnits(folder.name),
      path: fromUnits(folder.path),
      hidden: folder.hidden,
    })),
    truncated: listing.truncated,
  };
}

export async function createBrowseDirectory(path, name) {
  try {
    const reply = await invoke('pick_directory', { browsePath: toUnits(path), createName: toUnits(name) });
    if (!Array.isArray(reply?.created)) throw Error('Folder browser is unavailable');
    return fromUnits(reply.created);
  } catch (reason) {
    throw remoteFailure(reason) ?? reason;
  }
}

export async function displayTitle(title, localizedDefault) {
  return fromUnits(await invoke('workspace_display_title', {
    title: toUnits(title), localizedDefault: toUnits(localizedDefault)
  }));
}

function workspaceView(view) {
  return { ...view, id: view.workspaceId };
}

export async function command(name, payload) {
  try {
    const result = await invoke(name, payload === undefined ? {} : { request: JSON.stringify(payload) });
    return JSON.parse(result);
  } catch (reason) {
    throw remoteFailure(reason) ?? reason;
  }
}

export async function listWorkspaces() {
  return (await command('list_workspaces')).map(workspaceView);
}

export async function createWorkspace(path) {
  const result = await command('create_workspace', { path });
  return { workspace: workspaceView(result.workspace), created: result.created };
}

export async function renameWorkspace(workspaceId, title) {
  const { workspace } = await command('rename_workspace', { workspaceId, title });
  return workspaceView(workspace);
}

export function removeWorkspace(workspaceId) {
  return command('delete_workspace', { workspaceId });
}

export async function insertSessionBefore(workspaceId, sessionId, beforeSessionId) {
  const { workspace } = await command('order_workspace_session', {workspaceId, sessionId, beforeSessionId});
  return workspaceView(workspace);
}

export async function listWorkspaceSessions(workspaceId) {
  const result = await invoke('list_workspace_sessions', { workspaceId });
  return JSON.parse(result);
}

export async function setSessionPin(sessionId, pinned) {
  try {
    return JSON.parse(await invoke('set_session_pin', { sessionId: toUnits(sessionId), pinned }));
  } catch (reason) {
    throw remoteFailure(reason) ?? reason;
  }
}

const historySessions = new Map();

export function leaseForSession(sessionId) {
  for (const [lease, active] of historySessions) if (active === sessionId) return lease;
}

export async function openSessionHistory(workspaceId, sessionId) {
  const lease = await invoke('open_session_history', { workspaceId, sessionId: toUnits(sessionId) });
  historySessions.set(lease, sessionId);
  return lease;
}

export async function sessionHistoryPage(lease, beforeSeq, throughSeq) {
  const request = { maxMessages: 500, turnWindow: { minMessages: 50, minTurns: 2 } };
  if (beforeSeq !== undefined) request.beforeSeq = beforeSeq;
  if (throughSeq !== undefined) request.throughSeq = throughSeq;
  return JSON.parse(await invoke('session_history_page', { lease, request }));
}

export async function sessionOutputNext(lease, afterRevision) {
  const value = await invoke('session_output_next', {lease, afterRevision:afterRevision ?? null});
  return value === null ? null : JSON.parse(value);
}

export async function sessionHistoryTail(lease, after, through) {
  return JSON.parse(await invoke('session_history_tail', {lease, after, through}));
}

export async function sessionTurnOutline(lease) {
  return JSON.parse(await invoke('session_turn_outline', { lease }));
}

export function closeSessionHistory(lease) {
  historySessions.delete(lease);
  return invoke('close_session_history', { lease });
}
