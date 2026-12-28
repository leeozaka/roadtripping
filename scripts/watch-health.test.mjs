import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { createServer } from 'node:http';
import test from 'node:test';
import { isHealthy, observe, publishAlert } from './watch-health.mjs';

test('alerts once after consecutive failures and resolves after consecutive recoveries', () => {
  let state = { failures: 0, successes: 0, incident: null };
  const step = (healthy, second) => {
    state = observe(state, healthy, `2027-02-01T00:00:0${second}Z`, 2, 2);
    return state.event;
  };
  assert.equal(step(false, 1), undefined);
  assert.equal(step(true, 2), undefined);
  assert.equal(step(false, 3), undefined);
  assert.equal(step(false, 4), 'incident');
  assert.equal(step(false, 5), undefined);
  assert.equal(step(true, 6), undefined);
  assert.equal(step(true, 7), 'recovery');
  assert.deepEqual(state.incident, {
    startsAt: '2027-02-01T00:00:04Z',
    endsAt: '2027-02-01T00:00:07Z',
  });
  assert.equal(step(true, 8), undefined);
});

test('uses the health payload and sends matching incident and recovery labels', async t => {
  let healthy = true;
  let failDelivery = false;
  const received = [];
  const server = createServer(async (request, response) => {
    if (request.url === '/health') {
      response.end(JSON.stringify({ status: healthy ? 'ok' : 'unavailable' }));
    } else {
      response.statusCode = failDelivery ? 503 : 200;
      const chunks = [];
      for await (const chunk of request) chunks.push(chunk);
      received.push(JSON.parse(Buffer.concat(chunks).toString())[0]);
      response.end();
    }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const origin = `http://127.0.0.1:${server.address().port}`;
  assert.equal(await isHealthy(`${origin}/health`, 1000), true);
  healthy = false;
  assert.equal(await isHealthy(`${origin}/health`, 1000), false);
  const endpoint = `${origin}/api/v2/alerts`;
  const incident = { startsAt: '2027-02-01T00:00:04Z' };
  const recovery = { ...incident, endsAt: '2027-02-01T00:00:07Z' };
  await publishAlert(endpoint, incident, 'Smoke', 10_000, 1000);
  await publishAlert(endpoint, recovery, 'Smoke', 10_000, 1000);
  assert.deepEqual(received[0].labels, received[1].labels);
  assert.equal(received[0].startsAt, received[1].startsAt);
  assert.equal(received[1].endsAt, recovery.endsAt);
  failDelivery = true;
  await assert.rejects(publishAlert(endpoint, recovery, 'Smoke', 10_000, 1000));
});

test('exports both OTLP events and resolves an incident after a watcher restart', { timeout: 15000 }, async () => {
  let healthy = false;
  const alerts = [];
  const logs = [];
  const server = createServer(async (request, response) => {
    response.setHeader('Content-Type', 'application/json');
    if (request.url === '/health') {
      response.end(JSON.stringify({ status: healthy ? 'ok' : 'unavailable' }));
      return;
    }
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    const payload = Buffer.concat(chunks).toString();
    if (request.url === '/api/v2/alerts') alerts.push(JSON.parse(payload)[0]);
    if (request.url === '/v1/logs') logs.push(payload);
    response.end('{}');
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const directory = await mkdtemp(join(tmpdir(), 'roadtripping-watcher-'));
  const stateFile = join(directory, 'watch.json');
  let watcher;
  function start() {
    watcher = spawn(process.execPath, [fileURLToPath(new URL('./watch-health.mjs', import.meta.url))], {
      stdio: 'ignore',
      env: { ...process.env,
        ROADTRIPPING_HEALTH_URL: `${origin}/health`,
        ROADTRIPPING_ALERTMANAGER_URL: `${origin}/api/v2/alerts`,
        OTEL_EXPORTER_OTLP_LOGS_ENDPOINT: `${origin}/v1/logs`,
        ROADTRIPPING_WATCH_STATE: stateFile,
        ROADTRIPPING_WATCH_INTERVAL_SECONDS: '1',
        ROADTRIPPING_WATCH_FAILURES: '2',
        ROADTRIPPING_WATCH_RECOVERIES: '2',
      },
    });
  }
  async function stop() {
    if (!watcher || watcher.exitCode !== null) return;
    const exited = once(watcher, 'exit');
    watcher.kill('SIGTERM');
    assert.equal((await exited)[0], 0);
  }
  async function waitFor(check) {
    for (let attempt = 0; attempt < 60; attempt++) {
      if (await check()) return;
      await delay(100);
    }
    assert.fail('Watcher transition timed out');
  }

  try {
    start();
    await waitFor(() => alerts.length > 0);
    const original = JSON.parse(await readFile(stateFile, 'utf8'));
    await stop();
    healthy = true;
    start();
    await waitFor(async () => JSON.parse(await readFile(stateFile, 'utf8')) === null);
    await stop();
    assert.equal(alerts.at(-1).startsAt, original.startsAt);
    assert.deepEqual(alerts[0].labels, alerts.at(-1).labels);
    assert.ok(Date.parse(alerts.at(-1).endsAt) <= Date.now());
    assert.ok(logs.some(body => body.includes('Roadtripping health check failed.')));
    assert.ok(logs.some(body => body.includes('Roadtripping health check recovered.')));
  } finally {
    await stop();
    await new Promise(resolve => server.close(resolve));
    await rm(directory, { recursive: true, force: true });
  }
});
