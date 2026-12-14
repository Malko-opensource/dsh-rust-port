// Generated from the pinned Chat live quota event filter.
export function quotaEventCode(event) {
  const reason = event?.data?.reason;
  if (event?.type !== "turn/end" || reason?.kind !== "error") return undefined;
  const code = reason.error?.code;
  return code === "QUOTA" || code === "ACCOUNT_QUOTA" ? code : undefined;
}
