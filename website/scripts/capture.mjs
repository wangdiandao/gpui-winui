// Captures the Gallery pages shown on the website (Windows, with `agent-desktop` installed):
//   npm run capture -- <gallery executable> [slug...]
import { execFile, spawn } from 'node:child_process';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import sharp from 'sharp';
import { components } from '../component/catalog.mjs';

const [exe, ...only] = process.argv.slice(2);
if (!exe) throw new Error('Usage: npm run capture -- <gallery executable> [slug...]');
const out = fileURLToPath(new URL('../public/gallery/', import.meta.url));
const run = promisify(execFile);
const desktop = async (...args) => JSON.parse((await run('agent-desktop', args, { shell: true, maxBuffer: 1 << 24 })).stdout).data;

const pages = [{ slug: 'home' }, ...components].filter(({ slug }) => !only.length || only.includes(slug));
const jobs = pages.flatMap((page) => ['light', 'dark'].map((theme) => ({ ...page, theme })));
const temp = await mkdtemp(join(tmpdir(), 'gpui-winui-capture-'));
await mkdir(out, { recursive: true });

async function capture({ slug, id, theme }) {
  const home = slug === 'home';
  // The default Windows accent color, not the one of this computer.
  const app = spawn(exe, ['--theme', theme, '--default-accent', '--size', home ? '1400x900' : '1000x690', ...(home ? [] : ['--item', id])], { stdio: 'ignore' });
  try {
    let window;
    for (let tries = 0; !window && tries < 40; tries++) {
      await sleep(250);
      const data = await desktop('list-windows').catch(() => []);
      window = (Array.isArray(data) ? data : data.windows).find(({ pid }) => pid === app.pid);
    }
    if (!window) throw new Error('no window');
    await sleep(2500); // Page transitions and image decoding.
    const file = join(temp, `${slug}-${theme}.png`);
    await desktop('screenshot', '--window-id', window.id, `"${file}"`);
    const image = sharp(file);
    // Item pages keep the content beside the compact pane and below the title bar.
    const area = home ? { left: 1, top: 1, width: 1400, height: 900 } : { left: 49, top: 49, width: 950, height: 640 };
    await image.extract(area).webp({ quality: 82, effort: 6 }).toFile(join(out, `${slug}-${theme}.webp`));
  } finally {
    app.kill();
  }
}

const failed = [];
await Promise.all(Array.from({ length: 4 }, async () => {
  for (let job; (job = jobs.shift());) {
    await capture(job).catch(() => capture(job)).catch((error) => failed.push(`${job.slug} ${job.theme}: ${error.message}`));
  }
}));
await rm(temp, { recursive: true });
if (failed.length) {
  console.error(failed.join('\n'));
  process.exitCode = 1;
}
