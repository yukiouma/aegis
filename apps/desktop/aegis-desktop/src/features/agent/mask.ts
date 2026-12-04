/** What the API key column shows: the list response carries no key. */
export const MASKED_API_KEY = "••••••••";

/** The key with everything but its last four characters replaced. */
export function maskApiKey(key: string): string {
  return key.length <= 4 ? MASKED_API_KEY : MASKED_API_KEY + key.slice(-4);
}
