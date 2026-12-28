export function api(path: string, options?: RequestInit, accessToken?: string) {
  const headers = new Headers(options?.headers);
  if (accessToken) headers.set('Authorization', `Bearer ${accessToken}`);
  return fetch(`${process.env.ROADTRIPPING_API ?? 'http://127.0.0.1:4100'}${path}`, {
    ...options,
    headers,
    signal: AbortSignal.timeout(10000),
  });
}
