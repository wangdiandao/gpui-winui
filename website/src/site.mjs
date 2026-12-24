import { components, groups } from '../component/catalog.mjs';
import { docsRoute, sitePath } from './markdown.mjs';
import workspaceManifest from '../../Cargo.toml?raw';
import samplesSource from '../../apps/gallery/tests/website_samples.rs?raw';

const base = import.meta.env.BASE_URL;
const markdown = import.meta.glob('../../docs/**/*.md', { eager: true });
const controlImages = import.meta.glob('../../third_party/WinUI-Gallery/WinUIGallery/Assets/ControlImages/*.png', {
  eager: true, query: '?url', import: 'default',
});

export { components, groups };
export const projectName = 'GPUI WinUI';
export const api = 'https://docs.rs/gpui-winui/latest/gpui_winui/';

export const guides = Object.entries(markdown).map(([file, module]) => ({
  route: docsRoute(file.replace(/^(?:\.\.\/)+/, '')),
  module,
}));

/** The value of `name = "..."` in `[workspace.package]` or of a dependency's `version`. */
function manifestValue(pattern) {
  const value = workspaceManifest.match(pattern)?.[1];
  if (!value) throw new Error(`Cargo.toml has no match for ${pattern}`);
  return value;
}
export const packageVersion = manifestValue(/^\[workspace\.package\][^[]*?^version = "([^"]+)"/m);
export const gpuiVersion = manifestValue(/^gpui = .*version = "([^"]+)"/m);
export const rustVersion = manifestValue(/^rust-version = "([^"]+)"/m);

/** The compiled usage samples, by Gallery page id. */
export const samples = Object.fromEntries(
  [...samplesSource.matchAll(/^[ \t]*\/\/ sample: (\S+)\r?\n([\s\S]*?)^[ \t]*\/\/ end\r?$/gm)].map(([, id, body]) => {
    const lines = body.replace(/\r/g, '').trimEnd().split('\n');
    const indents = lines.filter((line) => line.trim()).map((line) => line.match(/^ */)[0].length);
    const indent = Math.min(...indents);
    return [id, lines.map((line) => line.slice(indent)).join('\n')];
  }),
);

export function controlImage(id) {
  const names = { CheckBox: 'Checkbox' };
  return Object.entries(controlImages).find(([file]) => file.endsWith(`/${names[id] ?? id}.png`))?.[1];
}

export const copy = {
  en: {
    docs: 'Docs', controls: 'Controls', theme: 'Theme', api: 'API reference', search: 'Search', skip: 'Skip to content',
    appearance: 'Appearance', light: 'Light', dark: 'Dark', system: 'Use system setting', language: '中文', menu: 'Menu',
    releases: 'Releases', contribute: 'Contribute', close: 'Close', links: 'Links', notices: 'Third-party notices',
    onThisPage: 'On this page', source: 'Source', usage: 'Usage', preview: 'In the Gallery', feature: 'Cargo feature',
    guidance: 'Microsoft Learn', copyCode: 'Copy', copiedCode: 'Copied', allControls: 'All controls', setup: 'Get started',
    overview: 'Overview', headline: 'WinUI 3 controls for GPUI apps', filter: 'Filter controls', noMatch: 'No controls match.',
    introduction: 'Build native desktop apps in Rust with the controls, theme resources, and materials of WinUI 3.',
    catalogIntro: 'Every control is ported from its WinUI 3 template and compared with the WinUI 3 Gallery in Light and Dark.',
    searchError: 'Search is unavailable right now. Reload the page to try again.',
    previous: 'Previous', next: 'Next', notMicrosoft: 'Not affiliated with or endorsed by Microsoft.',
  },
  zh: {
    docs: '文档', controls: '控件', theme: '主题', api: 'API 参考', search: '搜索', skip: '跳到正文',
    appearance: '外观', light: '浅色', dark: '深色', system: '跟随系统', language: 'English', menu: '菜单',
    releases: '版本发布', contribute: '参与贡献', close: '关闭', links: '链接', notices: '第三方声明',
    onThisPage: '本页内容', source: '源码', usage: '用法', preview: '在 Gallery 中', feature: 'Cargo feature',
    guidance: 'Microsoft Learn', copyCode: '复制', copiedCode: '已复制', allControls: '全部控件', setup: '快速开始',
    overview: '概览', headline: '面向 GPUI 应用的 WinUI 3 控件', filter: '筛选控件', noMatch: '没有匹配的控件。',
    introduction: '使用 WinUI 3 的控件、主题资源与材质，以 Rust 构建原生桌面应用。',
    catalogIntro: '每个控件都移植自 WinUI 3 模板，并在浅色与深色主题下与 WinUI 3 Gallery 对照。',
    searchError: '搜索暂时不可用，请重新加载页面后再试。',
    previous: '上一页', next: '下一页', notMicrosoft: '本项目与 Microsoft 无关联，也未获其认可。',
  },
};

export function pagePath(route, lang) {
  return sitePath(base, [lang === 'zh' ? 'zh-CN' : '', route].filter(Boolean).join('/'));
}

export function docsNav(lang) {
  const zh = lang === 'zh';
  return [
    { title: copy[lang].docs, items: [
      { label: copy[lang].overview, route: 'docs' },
      { label: copy[lang].setup, route: 'docs/integration' },
      { label: zh ? '控件与移植约定' : 'Controls and porting', route: 'docs/component' },
      { label: zh ? '主题' : 'Theme', route: 'docs/theme/theme' },
    ] },
    { title: zh ? '项目' : 'Project', items: [
      { label: zh ? '架构' : 'Architecture', route: 'docs/architecture' },
      { label: zh ? '设计来源' : 'Design sources', route: 'docs/design-sources' },
      { label: zh ? '开发' : 'Development', route: 'docs/development' },
      { label: zh ? '版本与发布' : 'Versioning and releases', route: 'docs/release' },
    ] },
  ];
}

export function controlsNav(lang) {
  return [
    { items: [{ label: copy[lang].allControls, route: 'controls' }] },
    ...Object.entries(groups).map(([group, title]) => ({
      title: title[lang],
      items: components.filter((item) => item.group === group)
        .map((item) => ({ label: item.title, route: `controls/${item.slug}` })),
    })),
  ];
}

export function docPager(lang, route) {
  const pages = docsNav(lang).flatMap((section) => section.items);
  const index = pages.findIndex((item) => item.route === route);
  return index < 0 ? {} : { prev: pages[index - 1], next: pages[index + 1] };
}
