import type { APIRoute } from 'astro';
import * as oidc from 'openid-client';
import { authEnabled, configuration, publicOrigin } from '../../lib/session';

export const GET: APIRoute = async ({ session }) => {
  if (!authEnabled() || !session) return new Response(null, { status: 404 });
  try {
    const config = await configuration();
    const verifier = oidc.randomPKCECodeVerifier();
    const state = oidc.randomState();
    const nonce = oidc.randomNonce();
    session.set('oidc', { verifier, state, nonce }, { ttl: 600 });
    const url = oidc.buildAuthorizationUrl(config, {
      redirect_uri: new URL('/auth/callback', publicOrigin()).href,
      scope: 'openid email',
      code_challenge_method: 'S256',
      code_challenge: await oidc.calculatePKCECodeChallenge(verifier),
      state, nonce,
    });
    return new Response(null, { status: 303, headers: { Location: url.href, 'Cache-Control': 'no-store' } });
  } catch {
    return new Response('Sign-in is temporarily unavailable.', { status: 503, headers: { 'Cache-Control': 'no-store' } });
  }
};
