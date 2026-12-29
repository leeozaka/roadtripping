import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync, readdirSync, existsSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../', import.meta.url))
const read = name => readFileSync(resolve(root, name), 'utf8')
const list = name => readdirSync(resolve(root, name))

test('local documentation links resolve', () => {
  const files = ['README.md', 'AGENTS.md', 'SECURITY.md', 'tooling/README.md',
    ...list('docs').filter(f => f.endsWith('.md')).map(f => 'docs/' + f)]
  for (const file of files) {
    for (const [, target] of read(file).matchAll(/\]\(([^)]+)\)/g)) {
      if (target.startsWith('https://')) continue
      assert.ok(existsSync(resolve(root, dirname(file), target)), file + ' -> ' + target)
    }
  }
})

test('upstream skills and licenses match documented Git blobs', () => {
  const records = [...read('tooling/README.md').matchAll(/\| (skills\/\S+) \| ([0-9a-f]{40}) \|/g)]
  assert.equal(records.length, 9)
  for (const [, file, sha] of records) {
    const bytes = readFileSync(resolve(root, 'tooling', file))
    const id = createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex')
    assert.equal(id, sha, file)
  }
})

test('the coordinator routes to four leads and preserves the selected model', () => {
  const dir = 'tooling/codex/agents'
  const names = ['backend_lead','database_lead','frontend_lead','infra_lead','rt_analyst','rt_builder','rt_main']
  assert.deepEqual(list(dir).sort(), names.map(n => n + '.toml'))
  for (const name of names) {
    const file = read(dir + '/' + name + '.toml')
    assert.ok(file.startsWith('name = "' + name + '"'))
    assert.match(file, /^description = ".+"$/m)
    assert.match(file, /^developer_instructions = """[\s\S]+"""\s*$/m)
    if (name === 'rt_main') {
      assert.ok(read('AGENTS.md').includes(dir + '/rt_main.toml'))
      assert.doesNotMatch(file, /^model(?:_reasoning_effort)?\s*=/m)
      for (const lead of names.filter(n => n.endsWith('_lead'))) assert.ok(file.includes(lead))
      continue
    }
    assert.match(file, /^model_reasoning_effort = "(medium|high)"$/m)
    const model = name.endsWith('_lead') ? 'gpt-6.2-sol' : name === 'rt_builder' ? 'gpt-6.1-terra' : 'gpt-6-luna'
    assert.ok(file.includes('model = "' + model + '"'))
    assert.ok(read('AGENTS.md').includes(name))
  }
})

test('navigation references resolve and every sample screen is reachable', () => {
  const pages = new Map([...read('docs/preview.html').matchAll(/<section id="(\w+)"[^>]*>(.*?)<\/section>/gs)]
    .map(([, id, body]) => [id, body]))
  const links = html => [...html.matchAll(/href="#(\w+)"/g)].map(m => m[1])
  const seen = new Set(links(read('docs/preview.html').replace(/<main>.*?<\/main>/s, '')))
  for (const key of seen) {
    assert.ok(pages.has(key), key)
    for (const next of links(pages.get(key))) seen.add(next)
  }
  assert.equal(seen.size, pages.size)
  assert.ok(seen.has('checkout') && seen.has('balances'))
})

test('custom split reimburses the excluded payer and exposes a one-cent shortfall', () => {
  const { people, customExample: line } = JSON.parse(read('fixtures/money.json'))
  const sum = shares => Object.values(shares).reduce((a,b) => a + b, 0)
  assert.equal(sum(line.shares), line.total)
  assert.equal(line.total - sum(line.incompleteShares), line.unassigned)
  assert.equal(line.unassigned, 1)
  assert.ok(!(line.payer in line.shares))
  assert.deepEqual(people.map(id => (id === line.payer ? line.total : 0) - (line.shares[id] ?? 0)), line.balances)
})

test('paying the assigned shares leaves R$ 15 open without charging another traveler', () => {
  const { openBill: bill } = JSON.parse(read('fixtures/money.json'))
  const assigned = Object.values(bill.shares).reduce((sum, share) => sum + share, 0)
  assert.equal(bill.suggestedToPayer, assigned)
  assert.equal(bill.paid - assigned, bill.open)
  assert.equal(bill.open, 1500)
  assert.deepEqual(bill.afterAssignedSharesRepaid,
    { A: bill.open, B: 0, C: 0, D: 0, unassigned: -bill.open })
})

test('golden trip conserves cents, quantities and repayment signs at each step', () => {
  const {people, requested, steps} = JSON.parse(read('fixtures/money.json'))
  const net = Object.fromEntries(people.map(id => [id, 0]))
  let remaining = requested
  let spend = 0
  assert.deepEqual(steps[0].shares, {B:501,C:500})
  assert.equal(steps[0].payer, 'A')
  assert.equal(steps[0].remaining, 1)
  for (const step of steps) {
    if (step.payer) {
      const shares = Object.values(step.shares)
      assert.equal(shares.reduce((a,b) => a+b, 0), step.total)
      assert.ok(Math.max(...shares) - Math.min(...shares) <= 1)
      net[step.payer] += step.total
      for (const [id, share] of Object.entries(step.shares)) net[id] -= share
      remaining -= step.quantity
      assert.equal(remaining, step.remaining)
      spend += step.total
    } else {
      assert.ok(step.amount > 0 && -net[step.from] >= step.amount && net[step.to] >= step.amount)
      net[step.from] += step.amount
      net[step.to] -= step.amount
    }
    assert.deepEqual(Object.values(net), step.balances)
    assert.equal(step.balances.reduce((a,b) => a+b, 0), 0)
    assert.equal(spend, step.spend)
  }
  assert.equal(remaining, 0)
  assert.ok(Object.values(net).every(balance => balance === 0))
})
