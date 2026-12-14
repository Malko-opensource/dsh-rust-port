// systemReady of PermissionPanel.tsx: whether the observed platform lets Computer Use act without setup.
export function systemReady(system) {
  switch (system.platform) {
    case 'darwin': return system.accessibility && system.screenRecording;
    case 'windows': return system.sessionLocked === false && system.captureAvailable;
    default: throw new Error(`Unexpected value: ${JSON.stringify(system)}`);
  }
}
