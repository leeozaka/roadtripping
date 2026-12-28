import type { APIRoute } from 'astro';
import { api } from '../lib/api';

export const GET: APIRoute = async () => {
  try {
    const response = await api('/health');
    return new Response(response.body, {
      status: response.status,
      headers: { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' },
    });
  } catch {
    return Response.json({ status: 'unavailable' }, { status: 503 });
  }
};
