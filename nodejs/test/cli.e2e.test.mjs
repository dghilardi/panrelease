import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const packageDir = fileURLToPath(new URL('../', import.meta.url));
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'panrelease npm '));
const consumer = path.join(root, 'consumer');
const bin = path.join(consumer, 'node_modules', '.bin', 'panrelease');
const env = {
  ...process.env,
  HOME: root,
  NO_COLOR: '1',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_CONFIG_GLOBAL: path.join(root, '.gitconfig'),
  GIT_TERMINAL_PROMPT: '0',
  npm_config_offline: 'true',
  npm_config_audit: 'false',
  npm_config_fund: 'false',
  npm_config_update_notifier: 'false',
  npm_config_cache: path.join(root, 'cache'),
  npm_config_userconfig: path.join(root, '.npmrc'),
};
delete env.NPM_CONFIG_USERCONFIG;
delete env.NODE_AUTH_TOKEN;

const read = (dir, file) => fs.readFileSync(path.join(dir, file), 'utf8');
const readJson = (dir, file) => JSON.parse(read(dir, file));
const write = (dir, file, content) => fs.writeFileSync(path.join(dir, file), content);

function run(cwd, command, args, { input, status = 0 } = {}) {
  const result = spawnSync(command, args, { cwd, env, input, encoding: 'utf8', timeout: 30000 });
  if (result.error) throw result.error;
  assert.equal(result.status, status,
    `${command} ${args.join(' ')} in ${cwd}\n${result.stdout}\n${result.stderr}`);
  return result;
}

function cli(cwd, args, options) {
  const { stdout, stderr } = run(cwd, bin, args, options);
  if (options?.status) {
    assert.equal(stdout, '');
    return stderr;
  }
  assert.equal(stderr, '');
  return stdout;
}

const git = (cwd, ...args) => run(cwd, 'git', args).stdout.trim();

function repository(name, version = '1.2.3') {
  const dir = path.join(root, name);
  fs.mkdirSync(dir);
  git(dir, 'init', '-b', 'main');
  git(dir, 'config', 'user.name', 'Panrelease Test');
  git(dir, 'config', 'user.email', 'test@example.org');
  write(dir, 'package.json', JSON.stringify({ name: 'fixture', version, private: true }) + '\n');
  return dir;
}

function commit(dir) {
  git(dir, 'add', '-A');
  git(dir, 'commit', '-m', 'Initial commit');
  return git(dir, 'rev-parse', 'HEAD');
}

let files;
before(() => {
  assert.ok(fs.existsSync(path.join(packageDir, 'pkg/panrelease_bg.wasm')), 'Run ./build.sh first');
  const pack = run(packageDir, 'npm', ['pack', '--json', '--pack-destination', root]);
  // npm returns either an array or an object keyed by package name.
  const [info] = Object.values(JSON.parse(pack.stdout));
  files = info.files.map(file => file.path);
  fs.mkdirSync(consumer);
  write(consumer, 'package.json', '{"name":"consumer","private":true}');
  run(consumer, 'npm', ['install', '--offline', path.join(root, info.filename)]);
});
after(() => fs.rmSync(root, { recursive: true, force: true }));

test('tarball includes the executable and WASM runtime and excludes tests', () => {
  for (const file of ['package.json', 'bin/index.js', 'pkg/panrelease.js', 'pkg/panrelease_bg.wasm']) {
    assert.ok(files.includes(file), file);
  }
  assert.ok(!files.some(file => file.startsWith('test/') || /\.test\.m?js$/.test(file)));
});

test('help and version use stdout, invalid arguments use stderr and status 2', () => {
  const help = cli(consumer, ['--help']);
  assert.match(help, /Usage: panrelease/);
  for (const command of ['init', 'show', 'release', 'skill', '--path']) assert.ok(help.includes(command));
  assert.equal(cli(consumer, ['--version']).trim(), `panrelease ${readJson(packageDir, 'package.json').version}`);
  for (const bad of ['--definitely-not-a-flag', 'not-a-subcommand']) {
    assert.ok(cli(consumer, [bad], { status: 2 }).includes(bad));
  }
});

test('show and skill print produce exact, scriptable output', () => {
  const dir = repository('show', '1.2.3+feat.r4');
  assert.equal(cli(dir, ['show']), '1.2.3+feat.r4\n');
  assert.equal(cli(dir, ['show', '--format', 'docker-tag']), '1.2.3_feat.r4\n');
  assert.equal(cli(consumer, ['skill', 'print']), read(packageDir, '../skills/panrelease/SKILL.md'));
});

test('interactive init reads piped answers and creates agent instructions', () => {
  const dir = repository('interactive');
  const input = 'v{{version}}\ny\nmain\ny\nconventional\nn\ny\ny\n';
  const output = cli(dir, ['init', '--interactive'], { input });
  assert.match(output, /Tag template/);
  assert.match(output, /Created .*\.panproject\.toml/);
  assert.match(output, /AGENTS\.md/);
  const config = read(dir, '.panproject.toml');
  for (const setting of [
    'software = "Git"', 'force_sign = true', 'tag_template = "v{{version}}"',
    '[vcs.strict]\nmainline = "main"', '[changelog]\nfrom_commits = true',
    'commit_format = "conventional"', 'include_scope = false', 'include_unmatched = true',
    '[modules.root]\npath = "."\npackageManager = "Npm"',
  ]) assert.ok(config.includes(setting), setting);
  assert.match(read(dir, 'AGENTS.md'), /<!-- panrelease:start -->[\s\S]*<!-- panrelease:end -->/);
});

test('a missing lockfile fails before any write, commit or tag', () => {
  const dir = repository('missing-lockfile');
  cli(dir, ['init']);
  const before = read(dir, 'package.json');
  const head = commit(dir);
  assert.match(cli(dir, ['release', 'patch'], { status: 1 }), /lockfile/i);
  assert.equal(read(dir, 'package.json'), before);
  // An existing directory is not a lockfile either.
  fs.mkdirSync(path.join(dir, 'package-lock.json'));
  assert.match(cli(dir, ['release', 'patch'], { status: 1 }), /lockfile/i);
  assert.equal(read(dir, 'package.json'), before);
  assert.equal(git(dir, 'status', '--porcelain'), '');
  assert.equal(git(dir, 'rev-parse', 'HEAD'), head);
  assert.equal(git(dir, 'tag'), '');
});

test('relative --path runs Git, npm and hooks in the target directory with literal arguments', () => {
  const dir = repository('my npm project');
  const args = ['--path', path.relative(consumer, dir)];
  write(dir, '.panproject.toml', `[vcs]
software = "Git"
tag_template = "v{{version}}"

[modules.root]
path = "."
packageManager = "Npm"

[modules.root.hooks.after_rel]
check = ["node", "hook.cjs", "a b", "$HOME", "a&b"]
`);
  write(dir, 'hook.cjs', `require('node:assert/strict').deepEqual(process.argv.slice(2), ['a b', '$HOME', 'a&b']);`);
  run(dir, 'npm', ['install', '--package-lock-only']);
  write(dir, 'CHANGELOG.md', '# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- Handle spaces\n');
  commit(dir);

  const result = run(consumer, bin, [...args, 'release', 'patch']);
  assert.match(result.stdout, /running after_rel hook check/);
  assert.equal(readJson(dir, 'package.json').version, '1.2.4');
  const lock = readJson(dir, 'package-lock.json');
  assert.equal(lock.version, '1.2.4');
  assert.equal(lock.packages[''].version, '1.2.4');
  assert.match(read(dir, 'CHANGELOG.md'),
    /## \[Unreleased\]\s+## \[1\.2\.4\] \d{4}-\d{2}-\d{2}\s+### Fixed\s+- Handle spaces/);
  assert.equal(git(dir, 'status', '--porcelain'), '');
  assert.equal(git(dir, 'log', '-1', '--pretty=%s'), '1.2.4');
  assert.equal(git(dir, 'tag', '--points-at', 'HEAD'), 'v1.2.4');
  assert.deepEqual(git(dir, 'show', '--name-only', '--pretty=format:', 'HEAD').split('\n').sort(),
    ['CHANGELOG.md', 'package-lock.json', 'package.json']);
  assert.equal(cli(consumer, ['--path', dir, 'show']), '1.2.4\n');
});

test('an unavailable hook in a second module leaves all files untouched', () => {
  const dir = repository('preflight');
  run(dir, 'npm', ['install', '--package-lock-only']);
  write(dir, 'gradle.properties', 'version=1.2.3\n');
  write(dir, '.panproject.toml', `[modules.app]
path = "."
packageManager = "Npm"
main = true
[modules.app.hooks.after_rel]
mark = ["node", "-e", "require('fs').writeFileSync('hook-ran', '')"]
[modules.java]
path = "."
packageManager = "Gradle"
[modules.java.hooks.after_rel]
check = ["panrelease-unknown-command"]
`);
  const head = commit(dir);
  const error = cli(dir, ['release', 'patch'], { status: 1 });
  assert.match(error, /panrelease-unknown-command/);
  assert.match(error, /module 'java'/);
  assert.equal(git(dir, 'status', '--porcelain'), '');
  assert.equal(git(dir, 'rev-parse', 'HEAD'), head);
  assert.equal(git(dir, 'tag'), '');
});
