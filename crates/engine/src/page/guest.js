// One look at the meeting page. Says where the guest is and what to press next.
// The names of buttons and fields change now and then: this file is the only place that knows them.
(o => {
  const S = window.__spareseat ||= { pressed: {}, inside: false };
  const docs = [[document, 0, 0]];
  for (const f of document.querySelectorAll('iframe')) {
    try {
      const r = f.getBoundingClientRect();
      if (f.contentDocument && r.width) docs.push([f.contentDocument, r.x, r.y]);
    } catch {}
  }
  const seen = e => {
    const r = e.getBoundingClientRect(), c = getComputedStyle(e);
    return r.width > 0 && r.height > 0 && c.visibility !== 'hidden' && c.display !== 'none' && c.opacity !== '0';
  };
  const all = css => docs.flatMap(([d]) => [...d.querySelectorAll(css)]);
  const one = css => all(css).find(seen);
  const label = e => ((e.getAttribute('aria-label') || '') + '\n' + (e.innerText || e.value || '')).trim();
  const button = re => all('button,[role=button],[role=menuitem],[role=menuitemcheckbox],a').find(e => seen(e) && label(e).split('\n').some(l => re.test(l.trim())));
  const off = e => e.disabled || e.getAttribute('aria-disabled') === 'true' || e.classList.contains('disabled');
  const page = docs.map(([d]) => d.body ? d.body.innerText : '').join('\n').replace(/[‘’]/g, "'");
  const says = re => re.test(page);
  const number = e => { const m = e && label(e).match(/\d+/); return m ? +m[0] : null; };

  const place = (e, more) => {
    e.scrollIntoView({ block: 'nearest' });
    const r = e.getBoundingClientRect(), d = docs.find(([d]) => d === e.ownerDocument) || docs[0];
    return { x: r.x + d[1] + r.width / 2, y: r.y + d[2] + r.height / 2, ...more };
  };
  // The same thing is not pressed again before the page had time to answer.
  const ready = (key, wait) => {
    const now = Date.now();
    if (now - (S.pressed[key] || 0) < wait) return false;
    S.pressed[key] = now;
    return true;
  };
  const press = (key, e, wait = 4000) => e && !off(e) && ready(key, wait) ? place(e, { press: true }) : null;
  const type = (key, e, text) => e && text && e.value !== text && ready(key, 2500) ? place(e, { text }) : null;

  // Without what the meeting adds, such as "(Guest)" or "Unverified".
  const clean = n => {
    let was;
    n = (n || '').split('\n')[0].trim();
    do { was = n; n = n.replace(/\s*(\((guest|unverified|external|you|me|host|co-host|organi[sz]er)[^)]*\)|,?\s+unverified)$/i, '').replace(/(\))\s+\d+$/, '$1').trim(); } while (n !== was);
    return n;
  };
  const own = n => { const w = x => x.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim(); return w(n) === w(o.name); };
  // The people on the page besides the guest: who speaks, and who is the only one there.
  const voices = tiles => {
    const others = tiles.map(t => ({ ...t, name: clean(t.name) })).filter(t => t.name && t.name.length <= 80 && !own(t.name));
    const names = [...new Set(others.map(t => t.name))];
    return { speaking: [...new Set(others.filter(t => t.on).map(t => t.name))], names };
  };
  const alone = (v, people) => ({ speaking: v.speaking, only: people === 2 && v.names.length === 1 ? v.names[0] : null });

  const at = (phase, more = {}) => ({ phase, title: document.title, act: null, ...more });
  const host = location.hostname;
  if (/(^|\.)(accounts\.google\.com|login\.microsoftonline\.com|login\.live\.com|login\.microsoft\.com)$/.test(host)) return at('help', { note: 'sign-in' });

  const GLOW = '.Oaajhc,.HX2H7,.wEsLMd,.OgVli,.kssMZb,.BlxGDf';
  const sites = {
    meet() {
      const leave = one('button[aria-label*="Leave call" i]');
      const lobby = says(/Asking to be let in|You'll join the call when someone lets you|Waiting for the host to join|Please wait until a meeting host/i);
      if (leave && !lobby) {
        const act = press('ok', button(/^(Got it|Join now|Dismiss)$/i), 3000)
          || (o.captions && !one('[aria-label*="Turn off captions" i]') && press('captions', one('[aria-label*="Turn on captions" i]'), 20000));
        const tiles = new Set(all('[data-participant-id]').map(e => e.getAttribute('data-participant-id'))).size;
        const lines = [];
        for (const img of all('[role=region][aria-label*="Captions" i] img')) {
          const head = img.parentElement;
          let block = head;
          while (block.parentElement && block.innerText.trim() === head.innerText.trim() && block.getAttribute('role') !== 'region') block = block.parentElement;
          const who = head.innerText.trim(), text = block.innerText.trim();
          if (who && text.startsWith(who)) lines.push({ who: clean(who), text: text.slice(who.length).trim() });
        }
        const people = number(one('button[aria-label^="People" i]')) || tiles || null;
        const heads = [...new Map(all('[data-participant-id]').map(e => [e.getAttribute('data-participant-id'), e])).values()]
          .filter(e => !e.hasAttribute('data-self-name') && !e.querySelector('[data-self-name]'))
          .map(e => ({ name: (e.querySelector('span.notranslate') || {}).textContent, on: e.matches(GLOW) || !!e.querySelector(GLOW) }));
        // The captions carry sure names. The glow around a picture has names that Meet changes often.
        const v = voices(heads);
        if (lines.length || v.names.length > 1 && v.speaking.length === v.names.length) v.speaking = [];
        return at('inside', { act, people, ...alone(v, people), lines, title: document.title.replace(/^Meet\s*[-–]\s*|\s*[-–]\s*Meet$/g, '') });
      }
      if (S.inside && says(/You left the meeting|The call ended|call has ended|Return to home screen|You've been removed|meeting has ended/i)) return at('over');
      if (says(/denied your request|denied the request|No one responded to your request/i)) return at('failed', { note: 'denied' });
      if (one('[data-startup-code="217"]') || says(/Check your meeting code|Invalid video call name|meeting code has expired/i)) return at('failed', { note: 'not-found' });
      if (says(/You can't join this video call/i)) return at('help', { note: 'guests-refused' });
      if (lobby) return at('lobby');
      const name = one('input[type=text][aria-label*="name" i],input[type=text][placeholder*="name" i]');
      const act = press('guest', button(/^Continue as guest$/i)) || press('ok', button(/^(Got it|Dismiss)$/i))
        || press('mic', one('[aria-label*="Turn off microphone" i]'), 2500)
        || (o.picture ? press('camera', one('[aria-label*="Turn on camera" i]'), 6000) : press('camera', one('[aria-label*="Turn off camera" i]'), 2500))
        || type('name', name, o.name)
        || ((!name || name.value) && press('join', button(/^(Ask to join|Ask to join anyway|Join now|Join|Join anyway|Join the call now|Join here too)$/i), 8000));
      return at('asking', { act });
    },
    teams() {
      const lobby = says(/Someone will let you in|let you in soon|Waiting for someone to let you in|Waiting to be admitted|When the meeting starts, we'll let people know/i);
      const leave = one('#hangup-button,[data-tid="hangup-main-btn"]');
      const join = one('[data-tid="prejoin-join-button"]') || button(/^Join now$/i);
      if (leave && !join && (S.inside || !lobby)) {
        let act = press('ok', button(/^(Dismiss|Got it)$/i), 5000);
        const wrapper = all('[data-tid="closed-caption-renderer-wrapper"],[data-tid="closed-caption-v2-virtual-list-content"],[data-tid="closed-captions-renderer"]')[0];
        if (!act && o.captions && !wrapper && !S.captioned) {
          const item = button(/^(Captions|Show live captions|Turn on live captions)$/i), menu = button(/^Language and speech$/i);
          if (item) { act = press('captions', item); S.captioned = true; }
          else if (menu) act = press('language', menu, 5000);
          else act = press('more', one('#callingButtons-showMoreBtn,button[aria-label="More"],button[aria-label="More options"]'), 30000);
        }
        const authors = wrapper ? [...wrapper.querySelectorAll('[data-tid="author"]')] : [];
        const texts = wrapper ? [...wrapper.querySelectorAll('[data-tid="closed-caption-text"]')] : [];
        const lines = texts.map((t, i) => ({ who: authors[i] ? clean(authors[i].innerText) : '', text: t.innerText.trim() }));
        // Each picture has an outline that Teams marks while its person speaks. Its frame carries the name.
        const outlines = all('[data-tid="voice-level-stream-outline"]').map(e => {
          const f = e.closest('[data-stream-type][data-tid]') || e.querySelector('[data-stream-type][data-tid]');
          const item = e.closest('[role=menuitem][aria-label]');
          const name = f ? f.getAttribute('data-tid') : item ? item.getAttribute('aria-label').split(',')[0] : '';
          let marked = false;
          for (let p = e; p; p = p.parentElement) marked ||= p.classList.contains('vdi-frame-occlusion');
          const style = e.getAttribute('style') || '', moved = S.styles && S.styles.has(e) && S.styles.get(e) !== style;
          return { e, name, style, marked, moved };
        });
        S.styles = new Map(outlines.map(t => [t.e, t.style]));
        S.marks ||= outlines.some(t => t.marked);
        // Without that mark the outline itself moves with the voice. All of them moving is only a new layout.
        const moving = outlines.filter(t => t.moved).length === 1;
        const people = number(one('#roster-button,[data-tid="roster-button"]'));
        const v = voices(outlines.map(t => ({ name: t.name, on: S.marks ? t.marked : moving && t.moved })));
        if (v.names.length > 2 && v.speaking.length === v.names.length) v.speaking = [];
        return at('inside', { act, people, ...alone(v, people), lines, title: document.title.replace(/\s*\|\s*Microsoft Teams.*$/, '') });
      }
      if (S.inside && says(/You've been removed|You have been removed|Meeting ended|Call ended|You left the meeting|Rejoin|Hope you had a great|meeting has ended/i)) return at('over');
      if (says(/denied access to the meeting|you were denied|request to join was declined/i)) return at('failed', { note: 'denied' });
      if (says(/meeting URL is incorrect|we couldn't find (the|this) meeting/i)) return at('failed', { note: 'not-found' });
      if (says(/Verify you're a real person/i)) return at('help', { note: 'person' });
      if (says(/only (people|users) with|sign in to join|need to sign in|must be signed in/i) && !join) return at('help', { note: 'sign-in' });
      if (lobby) return at('lobby');
      const isOn = e => e && (e.getAttribute('aria-checked') || e.getAttribute('aria-pressed') || (e.checked === undefined ? '' : String(e.checked)));
      const mic = all('[data-tid="toggle-mute"]')[0], camera = all('[data-tid="toggle-video"]')[0];
      const name = one('[data-tid="prejoin-display-name-input"]') || one('input[type=text][placeholder*="name" i]');
      const act = press('web', one('[data-tid="joinOnWeb"]') || button(/^(Continue on this browser|Join on the web instead|Use the web app instead)/i), 8000)
        || press('bare', button(/^Continue without audio or video$/i))
        || type('name', name, o.name)
        || (isOn(mic) === 'true' && press('mic', mic, 2500))
        || (isOn(camera) === String(!o.picture) && press('camera', camera, 6000))
        || ((!name || name.value) && press('join', join, 8000));
      return at('asking', { act });
    },
    zoom() {
      const leave = one('button[aria-label="Leave"],.footer__leave-btn') || all('#wc-footer button[aria-label*="Leave"]')[0];
      const before = one('#input-for-name,#inputname,button.preview-join-button,#joinBtn');
      const over = all('.zm-modal-body-title').some(e => /ended/i.test(e.innerText)) || says(/This meeting has been ended by host|You have been removed|removed from the meeting by/i);
      if (S.inside && (over || says(/Thank you for attending|meeting has ended/i) && !leave)) return at('over');
      if (says(/automated bots aren't allowed|must use Zoom RTMS|detected you may be a bot/i)) return at('help', { note: 'zoom-bots' });
      const lobby = says(/the meeting host will let you in|We've let them know you're here|Waiting for the host to start|The host has another meeting in progress/i);
      if (leave && !before && (S.inside || !lobby)) {
        const act = press('sound', one('button.join-audio-by-voip__join-btn') || button(/^Join Audio by Computer$/i), 6000)
          || press('ok', all('.zm-modal button,.ReactModal__Content button,[role=dialog] button').find(e => seen(e) && /^(Got it|OK)$/i.test(e.innerText.trim())), 4000)
          || (o.captions && !one('button[aria-label="Hide Captions"]') && press('captions', one('button[aria-label="Show Captions"]'), 30000));
        const foot = '.video-avatar__avatar-footer', people = number(one('button[aria-label*="participants list" i]'));
        const active = '.speaker-active-container__video-frame,.speaker-bar-container__video-frame--active,[class*="single-"][class*="-container__video-frame"]';
        const v = voices(all(foot).map(e => ({ name: e.innerText, on: !!e.closest(active) })));
        const lines = all('#live-transcription-subtitle,.live-transcription-subtitle__item').slice(0, 3).map(e => ({ who: '', text: e.innerText.trim() })).filter(l => l.text);
        return at('inside', { act, people, ...alone(v, people), lines, title: document.title.replace(/\s*[-–]\s*Zoom.*$/, '') });
      }
      if (/^Error - Zoom/.test(document.title) || says(/This meeting link is invalid|Invalid meeting ID/i)) return at('failed', { note: 'not-found' });
      if (says(/passcode (is )?(wrong|incorrect)|Passcode wrong/i)) return at('help', { note: 'passcode' });
      if (says(/sign in to join|requires authentication|only authenticated users/i) && !before) return at('help', { note: 'sign-in' });
      if (lobby) return at('lobby');
      const name = one('#input-for-name,#inputname'), code = one('#input-for-pwd,#inputpasscode');
      const mic = one('#preview-audio-control-button'), camera = one('#preview-video-control-button');
      const act = press('cookies', one('#onetrust-reject-all-handler'), 6000)
        || press('bare', button(/^Continue without microphone and camera$/i))
        || type('name', name, o.name) || type('code', code, o.passcode)
        || (mic && /^Mute/i.test(label(mic)) && press('mic', mic, 2500))
        || (camera && (o.picture ? /^Start/i : /^Stop/i).test(label(camera)) && press('camera', camera, 6000))
        || ((!code || code.value) && press('join', one('button.preview-join-button,#joinBtn'), 8000))
        || press('browser', button(/^Join from (your|this) browser$/i), 8000);
      if (!act && code && !code.value && !o.passcode) return at('help', { note: 'passcode' });
      return at('asking', { act });
    },
  };
  const r = sites[o.platform]();
  if (r.phase === 'inside') S.inside = true;
  if (r.act === false) r.act = null;
  return r;
})
