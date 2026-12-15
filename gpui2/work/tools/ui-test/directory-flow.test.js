import { afterEach, expect, it, vi } from 'vitest';
import { NativeDirectoryFlow as DirectoryFlow } from '../../app/src/shell-views/flow.js';
import { pickDirectory } from '../../app/src/desktop.js';
import { mountComponent } from './mount.svelte.js';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

const units = text => Array.from({ length: text.length }, (_, index) => text.charCodeAt(index));
const button = text => [...document.querySelectorAll('button')].find(node => node.textContent.trim() === text);
let mounted;

function open() {
  const element = document.body.appendChild(document.createElement('div'));
  const owner = { open: true, pick: pickDirectory, onPicked: vi.fn(), onCancel: vi.fn(), onError: vi.fn() };
  const component = mountComponent(DirectoryFlow, element, owner);
  mounted = { element, component };
  return owner;
}

afterEach(async () => {
  await mounted?.component.destroy();
  mounted?.element.remove();
  mounted = undefined;
  invoke.mockReset();
});

it('opens the product Browse dialog and selects a folder created through IPC', async () => {
  const parent = 'C:\\Work';
  const name = ' new folder';
  const path = `${parent}\\${name}`;
  invoke.mockImplementation(async (command, payload) => {
    expect(command).toBe('pick_directory');
    if (payload === undefined) return { browse: null };
    if (payload.createName) {
      expect(payload).toEqual({ browsePath: units(parent), createName: units(name) });
      return { created: units(path) };
    }
    const folders = payload.browsePath.length ? [{ name: units(name), path: units(path) }] : [];
    return { browse: { path: units(parent), parent: null, folders, truncated: false } };
  });
  const owner = open();
  await vi.waitFor(() => expect(button('New folder')?.disabled).toBe(false));
  button('New folder').click();
  await vi.waitFor(() => expect(document.querySelector('input[data-modal-autofocus]')).toBeTruthy());
  const nameInput = document.querySelector('input[data-modal-autofocus]');
  nameInput.value = name;
  nameInput.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(button('Create')?.disabled).toBe(false));
  button('Create').click();
  await vi.waitFor(() => {
    expect(button('Create')).toBeUndefined();
    expect(button(name.trim())).toBeTruthy();
    expect(button('Select folder')?.disabled).toBe(false);
  });
  button('Select folder').click();
  expect(owner.onPicked).toHaveBeenCalledExactlyOnceWith(path);
  expect(owner.onError).not.toHaveBeenCalled();
});

it('reports native cancellation without opening a Browse dialog', async () => {
  invoke.mockResolvedValue(null);
  const owner = open();
  await vi.waitFor(() => expect(owner.onCancel).toHaveBeenCalledTimes(1));
  expect(invoke).toHaveBeenCalledExactlyOnceWith('pick_directory');
  expect(document.querySelector('[role="dialog"]')).toBeNull();
  expect(owner.onPicked).not.toHaveBeenCalled();
});

it('previews an entered folder and keeps the selection when hidden entries are toggled', async () => {
  const parent = 'C:\\Work';
  const entry = (name, path, hidden = false) => ({ name: units(name), path: units(path), hidden });
  const hiddenPath = `${parent}\\.workspace`;
  const childPath = `${hiddenPath}\\logs`;
  invoke.mockImplementation(async (_command, payload) => {
    if (payload === undefined) return { browse: null };
    const current = String.fromCharCode(...payload.browsePath) || parent;
    const folders = current === parent ? [entry('.workspace', hiddenPath, true)]
      : current === hiddenPath ? [entry('logs', childPath)] : [];
    return { browse: { path: units(current), parent: null, folders, truncated: false } };
  });
  const owner = open();
  await vi.waitFor(() => expect(document.querySelector('input[type="checkbox"]')).toBeTruthy());
  const toggle = document.querySelector('input[type="checkbox"]');
  expect(button('.workspace')).toBeUndefined();
  toggle.click();
  await vi.waitFor(() => expect(button('.workspace')).toBeTruthy());
  button('.workspace').click();
  await vi.waitFor(() => expect(button('logs')).toBeTruthy());
  toggle.click();
  expect(button('.workspace')?.getAttribute('aria-current')).toBe('true');
  button('logs').click();
  await vi.waitFor(() => {
    expect(button('logs')?.getAttribute('aria-current')).toBe('true');
    expect(button('Select folder')?.disabled).toBe(false);
  });
  button('Select folder').click();
  expect(owner.onPicked).toHaveBeenCalledExactlyOnceWith(childPath);
});
