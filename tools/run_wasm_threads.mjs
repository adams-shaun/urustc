// Runs a module that is built with `tools/wasm.sh --threads`, as a page does:
//
//   node tools/run_wasm_threads.mjs [--dir PATH[::NAME]]... [--env NAME=VALUE]... MODULE ARGUMENT...
//
// Each thread is a worker with an instance of its own on the shared memory. The
// module starts them from its first thread, the only one that has the folders.
import { readFileSync, writeSync } from 'node:fs';
import { WASI } from 'node:wasi';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';

const FILE = new URL(import.meta.url);

/** A thread; its first word of the memory it shares with others counts them. */
function start(data, stackSizeMb) {
  const worker = new Worker(FILE, { workerData: data, resourceLimits: { stackSizeMb }, execArgv: ['--no-warnings'] });
  worker.on('error', (error) => { throw error; });
  return worker;
}

/** Runs `enter` of an instance; `preopens` are its folders. */
function run({ module, memory, threads, args, env, preopens, thread }) {
  const wasi = new WASI({ version: 'preview1', args, env, preopens, returnOnExit: true });
  const spawn = (argument) => {
    const id = Atomics.add(threads, 0, 1) + 1;
    start({ module, memory, threads, args, env, preopens: {}, thread: { id, argument } }, 16);
    return id;
  };
  const { exports } = new WebAssembly.Instance(module, {
    ...wasi.getImportObject(), env: { memory }, wasi: { 'thread-spawn': spawn },
  });
  if (!thread) {
    return wasi.start({ exports: { memory, _start: exports._start } });
  }
  wasi.initialize({ exports: { memory } });
  exports.wasi_thread_start(thread.id, thread.argument);
  return 0;
}

if (isMainThread) {
  const [preopens, env, rest] = [{}, {}, process.argv.slice(2)];
  while (rest[0]?.startsWith('--')) {
    const [option, value] = rest.splice(0, 2);
    if (option === '--dir') {
      const [path, name = path] = value.split('::');
      preopens[name] = path;
    } else if (option === '--env') {
      const at = value.indexOf('=');
      env[value.slice(0, at)] = value.slice(at + 1);
    } else {
      throw new Error(`unknown option ${option}`);
    }
  }
  const module = new WebAssembly.Module(readFileSync(rest[0]));
  // The limits are those that the module is linked with.
  const memory = new WebAssembly.Memory({ initial: 1056, maximum: 49152, shared: true });
  const threads = new Int32Array(new SharedArrayBuffer(4));
  // A worker, whose stack can be larger than this one's.
  const lead = start({ module, memory, threads, args: rest, env, preopens }, 64);
  lead.on('message', (code) => {
    if (process.env.COUNT_THREADS) {
      writeSync(2, `${threads[0]} threads started\n`);
    }
    process.exit(code);
  });
} else {
  try {
    const code = run(workerData);
    if (!workerData.thread) {
      parentPort.postMessage(code);
    }
  } catch (error) {
    writeSync(2, `${error.stack}\n`);
    process.kill(process.pid, 'SIGABRT');
  }
}
