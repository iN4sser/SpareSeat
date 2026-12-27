// Finds the meeting's own Leave button. Never "End meeting", which would end it for everyone.
(() => {
  const find = css => [...document.querySelectorAll(css)].find(e => e.getBoundingClientRect().width);
  const b = find('button.leave-meeting-options__btn--danger') || find('button[aria-label*="Leave call" i],#hangup-button,[data-tid="hangup-main-btn"],button[aria-label="Leave"],.footer__leave-btn');
  if (!b || /\bend\b/i.test(b.innerText)) return null;
  const r = b.getBoundingClientRect();
  return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
})()
