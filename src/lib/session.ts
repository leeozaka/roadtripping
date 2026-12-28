import * as oidc from 'openid-client';
import type { AstroSession } from 'astro';

export function authEnabled() {
  return Boolean(process.env.KEYCLOAK_ISSUER);
}

export function publicOrigin() {
  const origin = new URL(process.env.ROADTRIPPING_PUBLIC_ORIGIN ?? '');
  if (origin.origin !== origin.href.slice(0, -1) ||
      (origin.protocol !== 'https:' && !(origin.protocol === 'http:' && origin.hostname === '127.0.0.1'))) {
    throw new Error('Configure the Roadtripping public origin as HTTPS or HTTP on 127.0.0.1.');
  }
  return origin;
}

let discovery: Promise<oidc.Configuration> | undefined;
export function configuration() {
  if (!discovery) {
    const issuer = new URL(process.env.KEYCLOAK_ISSUER ?? '');
    const client = process.env.KEYCLOAK_CLIENT_ID;
    const secret = process.env.KEYCLOAK_CLIENT_SECRET;
    if (!client || !secret) throw new Error('Missing Keycloak client configuration.');
    const allowLoopback = issuer.protocol === 'http:' && issuer.hostname === '127.0.0.1';
    discovery = oidc.discovery(issuer, client, { client_secret: secret }, oidc.ClientSecretBasic(secret),
      { execute: allowLoopback ? [oidc.allowInsecureRequests] : [], timeout: 5 })
      .catch(error => {
        discovery = undefined;
        throw error;
      });
  }
  return discovery;
}

export async function tokenFor(session: AstroSession | undefined) {
  const auth = await session?.get('keycloak') as { accessToken: string; expiresAt: number } | undefined;
  if (!auth || auth.expiresAt <= Date.now()) {
    if (auth) session?.destroy();
    return undefined;
  }
  return auth.accessToken;
}
