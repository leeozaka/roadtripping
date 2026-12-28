import { defineConfig } from 'astro/config';
import node from '@astrojs/node';

export default defineConfig({
  output: 'server',
  session: { cookie: { secure: true, httpOnly: true, sameSite: 'lax' }, ttl: 3600 },
  adapter: node({ mode: 'standalone' }),
});
