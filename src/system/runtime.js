// Copied into pkg/snippets by wasm-bindgen (CommonJS target).
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

// wasm32 uses slash-separated paths even on Windows.
exports.resolvePath = file => path.resolve(file).split(path.sep).join('/');

exports.isFile = file => fs.statSync(file, { throwIfNoEntry: false })?.isFile() ?? false;
exports.isDirectory = file => fs.statSync(file, { throwIfNoEntry: false })?.isDirectory() ?? false;

// On Windows, npm and Corepack use .cmd shims. Run the JS entry points
// with Node so that package scripts never need a shell to parse our arguments.
function windowsPackageManager(dir, program) {
    if (!exports.isFile(path.join(dir, program + '.cmd'))) return;
    const entries = {
        npm: 'npm/bin/npm-cli.js',
        yarn: 'yarn/bin/yarn.js',
        pnpm: 'pnpm/bin/pnpm.cjs',
    };
    if (!Object.hasOwn(entries, program)) return;
    for (const entry of [entries[program], 'corepack/dist/' + program + '.js']) {
        const file = path.join(dir, 'node_modules', entry);
        if (exports.isFile(file)) return file;
    }
}

function resolveCommand(program, cwd) {
    if (!exports.isDirectory(cwd)) throw new Error(`Invalid working directory: ${cwd}`);
    const dirs = path.basename(program) === program
        ? (process.env.PATH ?? '').split(path.delimiter) : [cwd];
    const extensions = process.platform === 'win32' && !path.extname(program)
        ? ['.exe', '.com'] : [''];
    for (const dir of dirs) {
        for (const ext of extensions) {
            const file = path.resolve(cwd, dir, program + ext);
            try {
                fs.accessSync(file, fs.constants.X_OK);
                if (exports.isFile(file)) return [file];
            } catch {
                // Missing or inaccessible here. Continue searching PATH.
            }
        }
        if (process.platform === 'win32') {
            const script = windowsPackageManager(path.resolve(cwd, dir), program);
            if (script) return [process.execPath, script];
        }
    }
    throw new Error(`command not found: ${program} — check your PATH`);
}

exports.validateCommand = (program, cwd) => { resolveCommand(program, cwd); };

// Never join arguments into a shell command. Inherit output for hooks and
// capture it only for commands whose result is parsed by the release engine.
exports.runCommand = (program, args, cwd) => {
    const [executable, ...prefix] = resolveCommand(program, cwd);
    execFileSync(executable, [...prefix, ...args], { cwd, stdio: ['ignore', 'inherit', 'inherit'] });
};
exports.commandOutput = (program, args, cwd) =>
    execFileSync(program, args, { cwd, stdio: ['ignore', 'pipe', 'pipe'] });
