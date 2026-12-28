export function api(path: string, options?: RequestInit) {
  return fetch(`${process.env.ROADTRIPPING_API ?? 'http://127.0.0.1:4100'}${path}`, {
    ...options,
    signal: AbortSignal.timeout(5000),
  });
}
