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
  // A picture that never stands still, and how often it was drawn.
  const c = document.createElement('div'); c.style.cssText = 'position:fixed;inset:60% 0 0 0;font:120px monospace'; document.body.append(c);
  let n = 0, last = 0;
  const draw = () => { n++; c.textContent = n; c.style.background = `hsl(${n * 7 % 360} 80% 40%)`; if (c.isConnected) requestAnimationFrame(draw); };
  draw();
  const t = setInterval(() => { note(`drawn ${n - last} ${document.visibilityState}`); last = n; }, 3000); later(() => clearInterval(t), 13000);
  const a = new Audio('/speech.wav');
  a.play();
  document.querySelector('#stage').append(face);
}
