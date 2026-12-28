// Runs in a tab of its own, so the recording goes on whatever the meeting page does.
const setup = JSON.parse(document.getElementById('setup').textContent);
const $ = id => document.getElementById(id);
const ws = new WebSocket(`ws://${location.host}${location.pathname}ws`);
ws.binaryType = 'arraybuffer';
const opened = new Promise(r => ws.addEventListener('open', r, { once: true }));
const tell = m => ws.readyState === 1 && ws.send(JSON.stringify(m));
const marks = []; let stage_ = ''; Object.defineProperty(globalThis,'stage',{get:()=>stage_,set:v=>{stage_=v;marks.push([v,Math.round(performance.now())])}});
let  media, recorder, context, queue = Promise.resolve(), stopping = false, own = [];

const send = (kind, data) => {
  // One after the other, because a Blob is read in the background.
  queue = queue.then(async () => {
    const bytes = new Uint8Array(data instanceof Blob ? await data.arrayBuffer() : data);
    const out = new Uint8Array(bytes.length + 1);
    out[0] = kind;
    out.set(bytes, 1);
    ws.send(out);
  });
};
const kinds = {
  mp4: ['video/mp4;codecs=avc1.640028,mp4a.40.2', 'video/mp4;codecs=avc1.42E01F,mp4a.40.2', 'video/mp4;codecs=avc1.640028,opus', 'video/mp4;codecs=vp9,opus'],
  // VP9 makes smaller files, but a slow computer cannot keep up with it.
  webm: ['video/webm;codecs=vp8,opus', 'video/webm;codecs=vp9,opus', 'video/webm'],
  sound: ['audio/mp4;codecs=mp4a.40.2', 'audio/mp4;codecs=opus', 'audio/webm;codecs=opus'],
};

// Asks for the picture and the sound. A guest does so before it joins, so SpareSeat can show the way in.
async function look() {
  const o = setup;
  stage = 'line';
  await opened;
  stage = 'share';
  media = await navigator.mediaDevices.getDisplayMedia({
    video: { frameRate: { ideal: o.fps, max: o.fps }, width: { max: Math.round(o.height * 16 / 9) }, height: { max: o.height } },
    audio: { suppressLocalAudioPlayback: o.guest && !o.hear, echoCancellation: false, noiseSuppression: false, autoGainControl: false },
    systemAudio: 'include', windowAudio: 'system', selfBrowserSurface: 'exclude', surfaceSwitching: 'include', monitorTypeSurfaces: 'include',
  });
  if (o.view) view(media.getVideoTracks()[0].clone()).catch(() => {});
}
async function begin() {
  const o = setup;
  if (!media || media.getVideoTracks()[0].readyState !== 'live') await look();
  const picture = media.getVideoTracks()[0], sound = media.getAudioTracks()[0];
  let mic;
  if (o.microphone) {
    try {
      mic = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
      own.push(mic);
    } catch (e) { tell({ t: 'no-microphone' }); }
  }
  stage = 'sound';
  // Text only needs a small rate. Files get the full one.
  context = new AudioContext({ sampleRate: 16000 });
  await context.audioWorklet.addModule('worklet.js');
  stage = 'module';
  const full = new AudioContext({ sampleRate: 48000 }), mix = full.createMediaStreamDestination();
  const channels = mic ? 2 : 1;
  const tap = new AudioWorkletNode(context, 'tap', { numberOfInputs: 2, numberOfOutputs: 1, processorOptions: { channels } });
  tap.connect(context.destination);
  [sound && new MediaStream([sound]), mic].forEach((stream, i) => {
    if (!stream) return;
    context.createMediaStreamSource(stream).connect(tap, 0, i);
    full.createMediaStreamSource(stream).connect(mix);
  });
  tap.port.onmessage = e => { if (!paused && !stopping) send(2, e.data); };
  stage = 'file';
  let type = '';
  if (o.keep !== 'text') {
    const tracks = o.keep === 'sound' ? mix.stream.getTracks() : [picture, ...mix.stream.getTracks()];
    type = kinds[o.keep === 'sound' ? 'sound' : o.format].find(t => MediaRecorder.isTypeSupported(t)) || '';
    recorder = new MediaRecorder(new MediaStream(tracks), {
      ...(type && { mimeType: type }),
      videoBitsPerSecond: Math.round(o.height * o.height * 16 / 9 * Math.sqrt(o.fps / 15) * 0.95),
      audioBitsPerSecond: 96000, videoKeyFrameIntervalDuration: 4000,
    });
    recorder.ondataavailable = e => e.data.size && send(1, e.data);
    recorder.onerror = e => tell({ t: 'trouble', what: String(e.error) });
    recorder.start(1000);
  }
  picture.onended = () => { if (!stopping) tell({ t: 'ended' }); };
  tell({ t: 'started', type: recorder ? recorder.mimeType : '', channels, sound: !!sound });
  stage = 'end'; show(true);
}
// Until when the picture comes faster, because the person is using it.
let quick = 0;
// A small picture for SpareSeat's own window, a few times a second.
// It reads the frames directly, because a tab in the background does not play videos.
async function view(track) {
  own.push(new MediaStream([track]));
  const frames = new MediaStreamTrackProcessor({ track, maxBufferSize: 1 }).readable.getReader();
  const canvas = new OffscreenCanvas(1, 1), c = canvas.getContext('2d');
  let next = 0;
  for (;;) {
    // The recording goes first when the way is busy. The newest picture waits meanwhile, so the last one before a still page is never lost.
    while (performance.now() < next || ws.bufferedAmount > 500000) await new Promise(r => setTimeout(r, 40));
    const { value: f, done } = await frames.read();
    if (done || stopping) { f?.close(); return; }
    next = performance.now() + (performance.now() < quick ? 80 : 240);
    const w = Math.min(960, f.displayWidth), h = Math.round(w * f.displayHeight / f.displayWidth);
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    c.drawImage(f, 0, 0, w, h);
    f.close();
    send(3, await canvas.convertToBlob({ type: 'image/jpeg', quality: 0.65 }));
  }
}
let paused = false, seconds = 0;
function pause(on) {
  paused = on;
  if (recorder && recorder.state !== 'inactive') on ? recorder.pause() : recorder.resume();
}
async function finish() {
  if (stopping) return;
  stopping = true;
  if (recorder && recorder.state !== 'inactive') {
    await new Promise(done => { recorder.onstop = done; recorder.stop(); });
  }
  [media, ...own].forEach(s => s && s.getTracks().forEach(t => t.stop()));
  await queue;
  tell({ t: 'finished' });
}
ws.onmessage = e => ({ stop: finish, quick: () => { quick = performance.now() + 4000; }, pause: () => pause(true), resume: () => pause(false) })[e.data]?.();
ws.onclose = () => { [media, ...own].forEach(s => s && s.getTracks().forEach(t => t.stop())); };

const texts = setup.texts;
document.documentElement.lang = setup.lang;
document.dir = setup.lang === 'ar' ? 'rtl' : 'ltr';
function show(running) {
  $('head').textContent = running ? texts.running : texts.ready;
  $('note').textContent = running ? texts.keep : texts.how;
  $('go').hidden = setup.guest;
  $('go').textContent = running ? texts.stop : texts.choose;
  $('go').onclick = running ? () => tell({ t: 'ended' }) : async () => {
    try { await begin(); } catch (e) { tell({ t: 'refused', what: String(e) }); $('note').textContent = texts.refused; }
  };
  $('clock').hidden = !running;
}
setInterval(() => {
  if (!recorder && !context || paused || stopping) return;
  seconds++;
  $('clock').textContent = [seconds / 3600, seconds / 60 % 60, seconds % 60].map(n => String(Math.floor(n)).padStart(2, '0')).filter((n, i) => i || n !== '00').join(':');
}, 1000);
show(false);
