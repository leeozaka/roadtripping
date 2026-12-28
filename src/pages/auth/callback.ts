import type { APIRoute } from 'astro';
import * as oidc from 'openid-client';
import { authEnabled, configuration, publicOrigin } from '../../lib/session';

type PendingLogin = { verifier: string; state: string; nonce: string };

export const GET: APIRoute = async ({ session, url }) => {
  if (!authEnabled() || !session) return new Response(null, { status: 404 });
  const pending = await session.get('oidc') as PendingLogin | undefined;
  if (!pending) return new Response('Sign-in expired. Return to Roadtripping and try again.', {
    status: 400, headers: { 'Cache-Control': 'no-store', 'Referrer-Policy': 'no-referrer' },
  });
  session.delete('oidc');
  try {
    const callback = new URL('/auth/callback', publicOrigin());
    callback.search = url.search;
    const tokens = await oidc.authorizationCodeGrant(await configuration(), callback, {
      pkceCodeVerifier: pending.verifier,
      expectedState: pending.state,
      expectedNonce: pending.nonce,
      idTokenExpected: true,
    });
    const ttl = tokens.expires_in;
    if (!ttl || ttl <= 0) throw new Error('Missing token expiry');
    await session.regenerate();
    session.set('keycloak', { accessToken: tokens.access_token, expiresAt: Date.now() + ttl * 1000 }, { ttl });
    return new Response(null, { status: 303, headers: { Location: '/', 'Cache-Control': 'no-store', 'Referrer-Policy': 'no-referrer' } });
  } catch {
    return new Response('Sign-in failed. Return to Roadtripping and try again.', {
      status: 400, headers: { 'Cache-Control': 'no-store', 'Referrer-Policy': 'no-referrer' },
    });
  }
};
