// Checks every local link, anchor, and asset of the built site.
import { readFile, readdir, stat } from 'node:fs/promises';
import { join, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'parse5';
import { components } from '../component/catalog.mjs';
import { sitePath } from '../src/markdown.mjs';

const repositoryRoot = fileURLToPath(new URL('../../', import.meta.url));
const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const base = sitePath(process.env.PAGES_BASE ?? '/gpui-winui/');
const origin = new URL(process.env.PAGES_ORIGIN || 'https://wangdiandao.github.io').origin;
const isFile = async (path) => Boolean((await stat(path).catch(() => null))?.isFile());
const pages = new Map();
const errors = [];

for (const entry of await readdir(dist, { recursive: true, withFileTypes: true })) {
  if (!entry.isFile() || !entry.name.endsWith('.html')) continue;
  const file = join(entry.parentPath, entry.name);
  const route = base + file.slice(dist.length).split(sep).join('/').replace(/(^|\/)index\.html$/, '$1');
  const page = { ids: new Set(), links: [] };
  const nodes = [parse(await readFile(file, 'utf8'))];
  while (nodes.length) {
    const node = nodes.pop();
    for (const { name, value } of node.attrs ?? []) {
      if (name === 'id') page.ids.add(value);
      if (name === 'href' || name === 'src') page.links.push(value);
    }
    nodes.push(...(node.childNodes ?? []));
  }
  pages.set(route, page);
}

for (const [route, { links }] of pages) {
  for (const link of links) {
    const target = new URL(link, origin + route);
    if (target.origin !== origin) continue;
    const page = pages.get(target.pathname);
    if (page) {
      if (target.hash && !page.ids.has(decodeURIComponent(target.hash.slice(1)))) errors.push(`${route}: missing anchor ${link}`);
    } else if (!target.pathname.startsWith(base) || !(await isFile(join(dist, decodeURIComponent(target.pathname.slice(base.length)))))) {
      errors.push(`${route}: missing page or asset ${link}`);
    }
  }
}
for (const { slug, source } of components) {
  if (!(await isFile(join(repositoryRoot, source)))) errors.push(`${slug}: missing source ${source}`);
  for (const theme of ['light', 'dark']) {
    if (!(await isFile(join(dist, `gallery/${slug}-${theme}.webp`)))) errors.push(`${slug}: missing ${theme} capture`);
  }
}

if (errors.length) {
  console.error(errors.join('\n'));
  process.exit(1);
}
console.log(`Checked the links of ${pages.size} pages and ${components.length} controls.`);
