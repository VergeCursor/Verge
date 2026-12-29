document.querySelector('nav a[href="#setup"]').addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  const setup = document.getElementById("setup");
  setup.focus({ preventScroll: true });
  setup.scrollIntoView();
});

const devices = document.querySelector("figure");
const replay = devices.querySelector(".replay");
const reduced = matchMedia("(prefers-reduced-motion: reduce)");
let played = false;
function playHandoff() {
  played = true;
  devices.classList.remove("playing");
  // Commit the starting pose even when the previous run is still playing.
  void devices.offsetWidth;
  devices.classList.add("playing");
  replay.querySelector("span").textContent = "Replay handoff";
}
replay.hidden = false;
replay.addEventListener("click", playHandoff);
const observer = new IntersectionObserver(([entry]) => {
  if (entry.intersectionRatio >= 0.65 && !document.hidden && !reduced.matches && !played) {
    playHandoff();
  }
}, { threshold: [0, 0.65] });
observer.observe(devices);
document.addEventListener("visibilitychange", () => {
  if (!document.hidden && !played) {
    observer.unobserve(devices);
    observer.observe(devices);
  }
});
