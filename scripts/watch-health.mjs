import { readFile, rename, writeFile } from 'node:fs/promises';
import { setTimeout as delay } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';
import { SeverityNumber } from '@opentelemetry/api-logs';
import { OTLPLogExporter } from '@opentelemetry/exporter-logs-otlp-http';
import { resourceFromAttributes } from '@opentelemetry/resources';
import { BatchLogRecordProcessor, LoggerProvider } from '@opentelemetry/sdk-logs';

export function observe(state, healthy, now, failureThreshold, recoveryThreshold) {
  const failures = healthy ? 0 : state.failures + 1;
  const successes = healthy ? state.successes + 1 : 0;
  let { incident } = state;
  let event;
  if (failures === failureThreshold && (!incident || incident.endsAt)) {
    incident = { startsAt: now };
    event = 'incident';
  } else if (successes === recoveryThreshold && incident && !incident.endsAt) {
    incident = { ...incident, endsAt: now };
    event = 'recovery';
  }
  return { failures, successes, incident, event };
}

export async function isHealthy(url, timeoutMs) {
  try {
    const response = await fetch(url, {
      signal: AbortSignal.timeout(timeoutMs),
      redirect: 'error',
      headers: { Accept: 'application/json' },
    });
    if (!response.ok) {
      await response.body?.cancel();
      return false;
    }
    return (await response.json()).status === 'ok';
  } catch {
    return false;
  }
}

export async function publishAlert(endpoint, incident, target, intervalMs, timeoutMs) {
  const endsAt = incident.endsAt ?? new Date(Date.now() + Math.max(120_000, intervalMs * 4)).toISOString();
  const response = await fetch(endpoint, {
    method: 'POST',
    redirect: 'error',
    signal: AbortSignal.timeout(timeoutMs),
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify([{
      labels: { alertname: 'RoadtrippingUnavailable', service: 'roadtripping', target, severity: 'warning' },
      annotations: { summary: 'Roadtripping health check failed', description: 'Investigate the web, API, database, and Keycloak services.' },
      startsAt: incident.startsAt,
      endsAt,
    }]),
  });
  await response.body?.cancel();
  if (!response.ok) throw new Error('Alertmanager rejected the alert.');
}

function integer(name, defaultValue, max) {
  const value = Number(process.env[name] ?? defaultValue);
  if (!Number.isSafeInteger(value) || value < 1 || value > max) {
    throw new Error(`${name} must be a positive integer no greater than ${max}.`);
  }
  return value;
}

async function readIncident(filename) {
  try {
    const value = JSON.parse(await readFile(filename, 'utf8'));
    if (value && (
      typeof value.startsAt !== 'string' || !Number.isFinite(Date.parse(value.startsAt)) ||
      (value.endsAt !== undefined && (typeof value.endsAt !== 'string' || !Number.isFinite(Date.parse(value.endsAt))))
    )) throw new Error('Invalid watcher state.');
    return value;
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
}

async function storeIncident(filename, incident) {
  const temporary = `${filename}.${process.pid}.tmp`;
  await writeFile(temporary, JSON.stringify(incident) + '\n', { mode: 0o600 });
  await rename(temporary, filename);
}

async function run() {
  const url = new URL(process.env.ROADTRIPPING_HEALTH_URL ?? 'http://127.0.0.1:3000/health');
  const target = process.env.ROADTRIPPING_WATCH_TARGET ?? 'local';
  const endpoint = process.env.ROADTRIPPING_ALERTMANAGER_URL
    ? new URL(process.env.ROADTRIPPING_ALERTMANAGER_URL) : undefined;
  const intervalMs = integer('ROADTRIPPING_WATCH_INTERVAL_SECONDS', 30, 3600) * 1000;
  const timeoutMs = integer('ROADTRIPPING_WATCH_TIMEOUT_SECONDS', 10, 60) * 1000;
  const failureThreshold = integer('ROADTRIPPING_WATCH_FAILURES', 3, 100);
  const recoveryThreshold = integer('ROADTRIPPING_WATCH_RECOVERIES', 2, 100);
  const stateFile = process.env.ROADTRIPPING_WATCH_STATE ?? '.roadtripping-watcher.json';
  let state = { incident: await readIncident(stateFile), failures: 0, successes: 0 };
  const exportLogs = Boolean(process.env.OTEL_EXPORTER_OTLP_LOGS_ENDPOINT || process.env.OTEL_EXPORTER_OTLP_ENDPOINT);
  const provider = new LoggerProvider({
    resource: resourceFromAttributes({ 'service.name': 'roadtripping-health-watcher' }),
    processors: exportLogs ? [new BatchLogRecordProcessor({ exporter: new OTLPLogExporter() })] : [],
  });
  const logger = provider.getLogger('roadtripping-health');
  const stop = new AbortController();
  for (const signal of ['SIGTERM', 'SIGINT']) process.once(signal, () => stop.abort());

  function report(event, message, warning) {
    console[warning ? 'warn' : 'info'](JSON.stringify({ event, target, message }));
    logger.emit({
      severityNumber: warning ? SeverityNumber.WARN : SeverityNumber.INFO,
      severityText: warning ? 'WARN' : 'INFO',
      body: message,
      attributes: { 'event.name': event, 'roadtripping.target': target },
    });
  }

  try {
    while (!stop.signal.aborted) {
      const healthy = await isHealthy(url, timeoutMs);
      state = observe(state, healthy, new Date().toISOString(), failureThreshold, recoveryThreshold);
      if (state.event) {
        await storeIncident(stateFile, state.incident);
        const failed = state.event === 'incident';
        report(state.event, failed ? 'Roadtripping health check failed.' : 'Roadtripping health check recovered.', failed);
      }
      if (state.incident) {
        let delivered = !endpoint;
        if (endpoint) {
          try {
            await publishAlert(endpoint, state.incident, target, intervalMs, timeoutMs);
            delivered = true;
          } catch {
            report('alert_delivery_failed', 'Could not deliver the Roadtripping alert. Delivery will be retried.', true);
          }
        }
        if (state.incident.endsAt && delivered) {
          await storeIncident(stateFile, null);
          state.incident = null;
        }
      }
      await delay(intervalMs, undefined, { signal: stop.signal }).catch(error => {
        if (error.name !== 'AbortError') throw error;
      });
    }
  } finally {
    await provider.shutdown();
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  run().catch(error => {
    console.error(JSON.stringify({ event: 'watcher_failed', message: error.message }));
    process.exitCode = 1;
  });
}
