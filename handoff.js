document.querySelector('nav a[href="#setup"]').addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  const setup = document.getElementById("setup");
  setup.focus({ preventScroll: true });
  setup.scrollIntoView();
});

const devices = document.querySelector("figure");
const motion = devices.querySelector(".motion");
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
let paused = false;
let visible = false;

function updateMotion() {
  motion.hidden = reduced.matches;
  motion.classList.toggle("paused", paused);
  motion.setAttribute("aria-label", paused ? "Resume cursor animation" : "Pause cursor animation");
  devices.classList.toggle("playing", visible && !document.hidden && !paused && !reduced.matches);
}

motion.addEventListener("click", () => {
  paused = !paused;
  updateMotion();
});
const observer = new IntersectionObserver(([entry]) => {
  visible = entry.isIntersecting;
  updateMotion();
});
observer.observe(devices);
document.addEventListener("visibilitychange", updateMotion);
reduced.addEventListener("change", updateMotion);
updateMotion();
