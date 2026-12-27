const page = document.documentElement, all = q => [...document.querySelectorAll(q)];
const english = Object.fromEntries(all('[data-t]').map(e => [e.dataset.t, e.textContent]));
let lang = 'en', kind = 'txt', said = 0;

const two = n => String(n).padStart(2, '0');
function file() {
  const { title, lines } = talk[lang], cue = l => `${l[0]}: ${l[1]}`;
  const at = t => `00:00:${two(t)}`;
  document.getElementById('file').textContent = kind === 'srt'
    ? lines.map((l, i) => `${i + 1}\n${at(l[2])},000 --> ${at(l[3])},000\n${cue(l)}`).join('\n\n')
    : (kind === 'md' ? '# ' : '') + `${title}\n${kind === 'md' ? '\n' : ''}2026-12-28 10:00 · 42:20\n\n` + lines.map(l => kind === 'md' ? `[00:${two(l[2])}] **${l[0]}:** ${l[1]}` : `[00:${two(l[2])}] ${cue(l)}`).join('\n\n');
}
function speak() {
  const { lines } = talk[lang], [who, text] = lines[said % lines.length], row = document.createElement('li'), b = document.createElement('b');
  b.textContent = who;
  row.append(b, text);
  const list = document.getElementById('words');
  list.append(row);
  if (list.children.length > 6) list.firstChild.remove();
  all('.tile [data-w]').forEach(e => e.parentNode.classList.toggle('talks', e.textContent === who));
  said++;
}
function show(l) {
  lang = l in talk ? l : 'en';
  page.lang = lang;
  page.dir = lang === 'ar' ? 'rtl' : 'ltr';
  document.getElementById('lang').value = lang;
  all('[data-t]').forEach(e => { e.textContent = (lang === 'en' ? english : texts[lang])[e.dataset.t]; });
  all('[data-w]').forEach(e => { e.textContent = talk[lang].lines[e.dataset.w === '2' ? 3 : e.dataset.w][0]; e.previousElementSibling.textContent = e.textContent[0]; });
  all('[data-shot]').forEach(e => { e.src = `images/${lang}-${e.dataset.shot}.webp`; });
  all('[data-tutorial]').forEach(e => { e.href = `https://github.com/iN4sser/spareseat/blob/main/docs/${lang}.md`; });
  document.getElementById('words').replaceChildren();
  said = 0;
  for (let i = 0; i < 4; i++) speak();
  file();
}
document.getElementById('lang').onchange = e => { history.replaceState(null, '', '?lang=' + e.target.value); show(e.target.value); };
all('[data-kind]').forEach(b => { b.onclick = () => { kind = b.dataset.kind; all('[data-kind]').forEach(o => o.setAttribute('aria-selected', o === b)); file(); }; });
show(new URLSearchParams(location.search).get('lang') || navigator.languages.map(l => l.slice(0, 2)).find(l => l in talk));
if (!matchMedia('(prefers-reduced-motion:reduce)').matches) setInterval(() => document.hidden || speak(), 3600);

// Point the buttons at the files of the newest version. Without an answer they open the release page.
const agent = navigator.userAgent, os = /Android|iPhone|iPad/.test(agent) ? '' : /Windows/.test(agent) ? 'windows' : /Mac/.test(agent) ? 'mac' : /Linux/.test(agent) ? 'linux' : '';
all('[data-os]').forEach(a => a.classList.toggle('mine', a.dataset.os === os));
fetch('https://api.github.com/repos/iN4sser/spareseat/releases/latest').then(r => r.ok ? r.json() : Promise.reject()).then(({ assets }) => {
  const ends = { windows: '-setup.exe', mac: '.dmg', linux: '.AppImage' };
  all('[data-os]').forEach(a => {
    const found = assets.find(f => f.name.endsWith(ends[a.dataset.os]));
    if (!found) return;
    a.href = found.browser_download_url;
    if (a.dataset.os === os) document.getElementById('get').href = a.href;
  });
}).catch(() => { });
