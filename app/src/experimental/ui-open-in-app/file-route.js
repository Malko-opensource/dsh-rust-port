// The association reader of FileRouteAction.tsx: the owning Session's authorized route, read with fetch.

/**
 * Port of parseNativeFileApplications (packages/util/native-command/src/types.ts, browser-safe; no product copy):
 * validate file association metadata received from an authenticated Host.
 * @param value - decoded application list.
 * @returns validated application metadata.
 * @throws Error for malformed entries or unsupported icon URLs.
 */
export function parseNativeFileApplications(value) {
  if (!Array.isArray(value)) throw new Error('Invalid native application list');
  const applications = [];
  for (const entry of value) {
    if (typeof entry !== 'object' || entry === null
      || !('id' in entry) || !('name' in entry) || !('default' in entry) || !('icon' in entry)
      || typeof entry.id !== 'string' || entry.id.length === 0
      || typeof entry.name !== 'string' || typeof entry.default !== 'boolean'
      || !(entry.icon === null || (typeof entry.icon === 'string' && /^data:image\/(?:png|svg\+xml);base64,[A-Za-z0-9+/=]+$/.test(entry.icon)))) {
      throw new Error('Invalid native application entry');
    }
    applications.push({ id: entry.id, name: entry.name, default: entry.default, icon: entry.icon });
  }
  return applications;
}

/**
 * @param url - authenticated route of the file.
 * @param signal - aborts the read.
 * @returns the parsed applications, or null when the route is unavailable or the answer malformed.
 */
export async function queryRoute(url, signal) {
  try {
    const response = await fetch(url, { signal });
    if (!response.ok) return null;
    return parseNativeFileApplications(await response.json());
  } catch (_error) {
    // Unavailable routes and malformed responses leave file reveal as the fallback.
    return null;
  }
}
