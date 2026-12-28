import type { APIRoute } from 'astro';
import { api } from '../lib/api';
import { authEnabled, tokenFor } from '../lib/session';

const headers = { 'Cache-Control': 'private, no-store', 'X-Content-Type-Options': 'nosniff' };
const missing = () => new Response(null, { status: 404, headers });

export const GET: APIRoute = async ({ url, session }) => {
  const person = url.searchParams.get('person') ?? '';
  if (!/^\d{1,10}$/.test(person)) return missing();
  let path = '/trip';
  let token;
  if (authEnabled()) {
    token = await tokenFor(session);
    const trip = url.searchParams.get('trip') ?? '';
    if (!token || !/^[1-9]\d{0,18}$/.test(trip)) return missing();
    path = `/workspaces/${trip}`;
  }
  try {
    const response = await api(`${path}/travelers/${person}/photo`, undefined, token);
    if (response.status === 401 || response.status === 404 || response.status === 410) return missing();
    if (!response.ok) return new Response(null, { status: 503, headers });
    return new Response(response.body, { headers: { ...headers, 'Content-Type': 'image/jpeg' } });
  } catch {
    return new Response(null, { status: 503, headers });
  }
};
