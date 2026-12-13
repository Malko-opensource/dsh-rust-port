// Port of useOpenTargetGesture (OpenTargetButton.tsx): gestures are serialized, and each settled outcome goes to the
// app-wide announcer, which outlives the control and the panel holding it.

/**
 * @param setPending - receives the pending state (true while a gesture runs).
 * @returns act(execute, report, operation): runs one gesture unless one is in flight.
 */
export function openTargetGesture(setPending) {
  let inFlight = false;
  return (execute, report, operation) => {
    if (inFlight) return;
    inFlight = true;
    setPending(true);
    void execute(operation).then(report).finally(() => { inFlight = false; setPending(false); });
  };
}
