'use strict';

const COVERS = {
  agents: {
    series: 'SERIES 01',
    title: '智能体与技能图谱',
    base: 'typst/covers/agents-skill-graphs',
    motif: '有向拓扑图。底图留弱坐标轴与点阵，节点按层次疏密分布。',
    red: '只高亮一条可执行路径与目标节点，旁支边与候选节点退为灰阶。',
  },
  learning: {
    series: 'SERIES 02',
    title: '学习与决策',
    base: 'typst/covers/learning-decision',
    motif: '偏心等高线场与左侧标尺，用曲率疏密表达目标函数地形。',
    red: '只标一条最优策略轨迹与收敛点 π*，其余等高线退为灰阶。',
  },
  representation: {
    series: 'SERIES 03',
    title: '表示与抽象',
    base: 'typst/covers/representation-abstraction',
    motif: '三层等轴投影切片，逐层简化内部结构以表达商空间抽象。',
    red: '用一条贯通三层的垂直不变轴标注等价关系，交点用细环定界。',
  },
};

const CONTRAST = {
  dark: { bg: 'BASE', surface: 'L1', border: '1.3:1', ink: '16.0:1', sec: '8.1:1', accent: '7.2:1' },
  light: { bg: 'BASE', surface: 'L1', border: '1.3:1', ink: '14.4:1', sec: '6.0:1', accent: '5.7:1' },
};

const root = document.documentElement;
const coverButtons = [...document.querySelectorAll('.cover-card[role="tab"]')];
let activeCover = 'agents';

function currentTheme() {
  return root.dataset.theme === 'light' ? 'light' : 'dark';
}

function svgHref(base, theme) {
  return theme === 'light' ? `${base}.svg` : `${base}-dark.svg`;
}

function syncThemedAssets() {
  const theme = currentTheme();
  const isLight = theme === 'light';

  // Sync Typst-compiled SVGs with current theme
  for (const img of document.querySelectorAll('img[data-svg-base]')) {
    img.src = svgHref(img.dataset.svgBase, theme);
  }

  // Sync swatch hex labels directly from zen.css computed styles
  const styles = getComputedStyle(root);
  for (const swatch of document.querySelectorAll('.swatches > div')) {
    const variable = swatch.style.getPropertyValue('--swatch').match(/var\((--[\w-]+)\)/)?.[1];
    if (variable) {
      swatch.querySelector('code').textContent = styles.getPropertyValue(variable).trim().toUpperCase();
    }
  }
  const ratios = CONTRAST[theme];
  for (const el of document.querySelectorAll('[data-cr]')) {
    const key = el.dataset.cr;
    if (ratios[key]) el.textContent = ratios[key];
  }

  const label = document.getElementById('palette-mode-label');
  if (label) label.textContent = isLight ? 'PAPER · 暖纸白' : 'GRAPHITE · 石墨黑';

  if (themeButton) {
    themeButton.querySelector('span').textContent = isLight ? '石墨黑' : '暖纸白';
    themeButton.setAttribute('aria-label', isLight ? '切换石墨黑深色预览' : '切换暖纸白浅色预览');
  }

  updateCoverDetail(activeCover);
}

function updateCoverDetail(key) {
  activeCover = key;
  const cover = COVERS[key];
  const theme = currentTheme();
  const flag = theme === 'light' ? '' : '--input theme=graphite ';

  for (const button of coverButtons) {
    const active = button.dataset.cover === key;
    button.setAttribute('aria-selected', String(active));
    button.tabIndex = active ? 0 : -1;
  }

  const panel = document.getElementById('cover-detail');
  if (panel) panel.setAttribute('aria-labelledby', `tab-${key}`);

  const fields = {
    'cover-series': cover.series,
    'cover-title': cover.title,
    'cover-motif': cover.motif,
    'cover-red': cover.red,
    'cover-cmd': `typst compile ${flag}${cover.base}.typ cover.svg`,
  };
  for (const [id, value] of Object.entries(fields)) {
    const el = document.getElementById(id);
    if (el) el.textContent = value;
  }

  const typLink = document.getElementById('cover-typ-link');
  const svgLink = document.getElementById('cover-svg-link');
  if (typLink) typLink.href = `${cover.base}.typ`;
  if (svgLink) svgLink.href = svgHref(cover.base, theme);
}

for (const button of coverButtons) {
  button.addEventListener('click', () => updateCoverDetail(button.dataset.cover));
  button.addEventListener('keydown', (event) => {
    const index = coverButtons.indexOf(button);
    let next;
    if (event.key === 'ArrowRight') next = coverButtons[(index + 1) % coverButtons.length];
    if (event.key === 'ArrowLeft') next = coverButtons[(index - 1 + coverButtons.length) % coverButtons.length];
    if (event.key === 'Home') next = coverButtons[0];
    if (event.key === 'End') next = coverButtons.at(-1);
    if (next) {
      event.preventDefault();
      updateCoverDetail(next.dataset.cover);
      next.focus();
    }
  });
}

const themeButton = document.getElementById('theme');
if (themeButton) {
  themeButton.addEventListener('click', () => {
    root.dataset.theme = currentTheme() === 'light' ? 'dark' : 'light';
    syncThemedAssets();
  });
}

const gridButton = document.getElementById('grid-toggle');
if (gridButton) {
  gridButton.addEventListener('click', () => {
    const nextOn = root.dataset.grid !== 'on';
    root.dataset.grid = nextOn ? 'on' : 'off';
    gridButton.setAttribute('aria-pressed', String(nextOn));
    gridButton.setAttribute('aria-label', nextOn ? '隐藏 12 栏网格参考线' : '显示 12 栏网格参考线');
  });
}

syncThemedAssets();
