// tools/ci-skips: which checks a pull request may leave out. A wrong "skip" lets a fault through, so most of these say "runs".
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'

const tool = fileURLToPath(new URL('ci-skips', import.meta.url))
const folder = mkdtempSync(join(tmpdir(), 'ci-skips-'))
after(() => rmSync(folder, { recursive: true }))
cpSync(tool, join(folder, 'ci-skips.mjs'))
const { skips } = await import(join(folder, 'ci-skips.mjs'))

test('texts need no check, and the page does not need the tests of the installer', () => {
  assert.deepEqual(skips(['docs/research/a.md', 'backlog/tasks/isw-1 - A.md', 'README.md']), ['installer', 'page'])
  assert.deepEqual(skips(['web/style.css', 'docs/research/a.md']), ['installer'])
})

test('a file on no list runs everything, whatever else is there', () => {
  for (const file of ['installer/core/src/lib.rs', 'profiles/models.toml', 'common/testdata/images.txt', 'bootloader/main.c', '.github/workflows/ci.yml', 'tools/ci-skips', 'new/file', 'README.md.rs', 'docs'])
    assert.deepEqual(skips(['README.md', file]), [], file)
  assert.deepEqual(skips([]), [])
})

test('the proofs that the profiles name run the tests of the installer, which read them', () => {
  const proofs = [...readFileSync(new URL('../profiles/releases.toml', import.meta.url), 'utf8').matchAll(/^proof = "(.+)"/gm)].map(found => found[1])
  assert.ok(proofs.length >= 5)
  for (const proof of proofs) assert.deepEqual(skips([proof]), ['page'], proof)
})

test('it looks at the whole pull request, and at both places of a moved file', () => {
  const git = (...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'commit.gpgsign=false', ...args], { cwd: folder, encoding: 'utf8' })
  const write = (path, text) => (mkdirSync(dirname(join(folder, path)), { recursive: true }), writeFileSync(join(folder, path), text))
  const said = () => execFileSync(process.execPath, [join(folder, 'ci-skips.mjs')], { cwd: folder, encoding: 'utf8' })
  const pull = (name, ...steps) => {
    git('switch', '-qc', name, 'main')
    for (const step of steps) step(), git('add', 'docs', 'installer'), git('commit', '-qm', name)
    git('switch', '-q', '--detach', 'main')
    git('merge', '-q', '--no-ff', '-m', 'merge', name)
    return said()
  }
  git('init', '-qb', 'main')
  write('installer/a.rs', 'a long enough text to be known again\n'.repeat(9))
  write('docs/research/a.md', 'a')
  git('add', 'docs', 'installer'), git('commit', '-qm', 'main')
  assert.equal(pull('text', () => write('docs/research/a.md', 'b')), 'installer=skip\npage=skip\n')
  assert.equal(pull('code-then-text', () => write('installer/a.rs', 'b'), () => write('docs/research/a.md', 'c')), '')
  assert.equal(pull('moved', () => git('mv', 'installer/a.rs', 'docs/research/a.rs')) , '')
})

test('CI runs a check unless it was told to skip it, also when nothing was told', () => {
  const ci = readFileSync(new URL('../.github/workflows/ci.yml', import.meta.url), 'utf8')
  const asked = [...ci.matchAll(/needs\.skips\.outputs\.\w+ (\S+) '(\w+)'/g)].map(found => found.slice(1).join(' '))
  assert.ok(asked.length >= 3)
  assert.deepEqual([...new Set(asked)], ['!= skip'])
})
