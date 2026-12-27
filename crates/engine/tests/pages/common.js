// A practice meeting: before, in the lobby, inside, over. It notes what the guest did.
const app = document.getElementById('app'), log = [];
const note = x => { log.push(x); fetch('/note', { method: 'POST', body: x }); };
const later = (f, ms) => setTimeout(f, ms);
document.addEventListener('click', e => { if (!e.isTrusted) note('untrusted click'); });
let face;
navigator.mediaDevices.getUserMedia({ video: true, audio: true }).then(s => {
  face = document.createElement('video');
  Object.assign(face, { srcObject: s, autoplay: true, muted: true, width: 480 });
  const c = new AudioContext(), a = c.createAnalyser();
  c.createMediaStreamSource(s).connect(a);
  later(() => { const d = new Float32Array(2048); a.getFloatTimeDomainData(d); note('microphone ' + (Math.max(...d.map(Math.abs)) > 0.001 ? 'loud' : 'silent')); }, 1500);
});
function speak() {
  const a = new Audio('/speech.wav');
  a.play();
  document.querySelector('#stage').append(face);
}
