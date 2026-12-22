// The page's start (index.html loads it as main.js, which
// tools/build-web.sh compiles beside widget.js): loads the module, which
// starts the game (src/web.rs), and shows why on the page if it doesn't.
import init from "./widget.js";
// Keeps the page's options and the widget link in its address.
const q = location.search;
const open = document.getElementById("play-open");
if (open instanceof HTMLAnchorElement) open.href = (q && q !== "?" ? q + "&open" : "?open") + location.hash;
init().catch((e: unknown) => {
  const s = document.getElementById("status");
  if (!s) return;
  s.textContent = String(e);
  s.className = "error";
  s.style.display = "";
});
