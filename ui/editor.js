"use strict";
const $ = (id) => document.getElementById(id);
const make = (tag, text, cls) => {
  const el = document.createElement(tag);
  if (text !== undefined) el.textContent = text;
  if (cls) el.className = cls;
  return el;
};
const paths = {
  static: "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0",
  gradient: "M3 17V7m4.5 12V5M12 20V4m4.5 15V5M21 17V7",
  paint: "m10 13 8-10q4-2 3 2L11 15m-1-2q-4-2-5 3l-2 4q10 1 8-5Z",
  breathe: "M2 12h5l3-9 4 18 3-9h5",
  wave: "M2 7q5-5 10 0t10 0M2 12q5-5 10 0t10 0M2 17q5-5 10 0t10 0",
  spectrum: "M3 12a9 9 0 1 0 9-9M5 5l7-2-1 6M8 12a4 4 0 1 0 8 0",
  starlight: "M10 3Q9 11 2 12q7 1 8 9 1-8 8-9-7-1-8-9ZM19 2v5m-2.5-2.5h5M19 17v4m-2-2h4",
  reactive: "M3 12a9 9 0 1 1 9 9M7 12a5 5 0 1 1 5 5M3 21l9-9m-8 3v5h5",
  off: "M5 6a9 9 0 1 0 14 0M12 2v10",
  help: "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0M9 9a3 3 0 1 1 4.5 2.6Q12 12 12 14m0 3v.1",
  refresh: "M20 10a8 8 0 1 0-1 7M20 4v6h-6",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.5 1.5m13 13L20 20M4 20l1.5-1.5m13-13L20 4",
  save: "M5 3h12l4 4v12q0 2-2 2H5q-2 0-2-2V5q0-2 2-2ZM8 3v6h8V3M8 21v-7h8v7",
  profiles: "M3 5q0-1 1-1h6l2 3h8q1 0 1 1v11H3Z",
  apply: "M4 12h16m-6-6 6 6-6 6",
  close: "M6 6l12 12M6 18 18 6",
  play: "M6 4v16l13-8Z",
  pause: "M8 4v16m8-16v16",
  swap: "M3 8h17l-4-4M21 16H4l4 4",
  trash: "M4 6h16M9 6V3h6v3m3 0-1 15H7L6 6m4 4v7m4-7v7",
};
function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(svg.namespaceURI, "path");
  for (const [k, v] of Object.entries({
    d: paths[name],
    fill: "none",
    stroke: "currentColor",
    "stroke-width": 1.8,
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
  }))
    path.setAttribute(k, v);
  svg.append(path);
  return svg;
}
function button(text, fn, cls) {
  const el = make("button", text, cls);
  el.type = "button";
  el.onclick = fn;
  return el;
}
function iconButton(name, label, fn) {
  const b = button("", fn, "ghost");
  b.append(icon(name));
  b.title = label;
  b.setAttribute("aria-label", label);
  return b;
}
for (const id of ["refresh", "help", "close", "profiles", "save", "sun", "dim"])
  $(id).prepend(icon(id === "dim" ? "sun" : id));
$("apply").append(icon("apply"));

const modes = {
  static: ["Static", "#74d6ff"],
  gradient: ["Gradient", "#8cebb7"],
  paint: ["Per-key", "#e8b3ff"],
  breathe: ["Breathing", "#c5a5ff"],
  wave: ["Wave", "#71e6e1"],
  spectrum: ["Spectrum", "#ffab7b"],
  starlight: ["Starlight", "#ffe177"],
  reactive: ["Reactive", "#ff94bd"],
  off: ["Off", "#a0abb7"],
};
const black = () => [0, 0, 0];
const fresh = () => ({
  effect: "gradient",
  brightness: 80,
  colors: [
    [37, 255, 177],
    [165, 91, 255],
  ],
  count: 2,
  speed: 2,
  direction: 1,
  iso: false,
  pixels: Array.from({ length: 132 }, black),
});
const copy = (obj) => JSON.parse(JSON.stringify(obj));
const mix = (a, b, t) => a.map((v, i) => Math.round(v + (b[i] - v) * t));
const hex = (rgb) =>
  "#" +
  rgb
    .map((v) => v.toString(16).padStart(2, "0"))
    .join("")
    .toUpperCase();
const rgb = (str) =>
  str
    .replace("#", "")
    .match(/../g)
    .map((c) => parseInt(c, 16));
let s = fresh(),
  paused = matchMedia("(prefers-reduced-motion: reduce)").matches,
  painting = false,
  brushReady = false,
  undo = [],
  activeName = "",
  timer,
  seconds = 0,
  keys = [],
  revision = 0;
const animated = () => ["wave", "spectrum", "breathe", "reactive", "starlight"].includes(s.effect);
const gradient = (i) => mix(...s.colors, s.direction === 1 ? (i % 22) / 21 : Math.floor(i / 22) / 5);
function rainbow(t) {
  return [0, 1, 2].map((n) =>
    Math.round(42 + 213 * Math.max(0, Math.min(1, Math.abs(((t * 6 + 6 + [0, 4, 2][n]) % 6) - 3) - 1))),
  );
}
function colorAt(i, t) {
  const h = t / 7,
    k = i % 22;
  switch (s.effect) {
    case "off":
      return black();
    case "paint":
      return s.pixels[i];
    case "gradient":
      return gradient(i);
    case "wave":
      return rainbow(1 + k / 24 + (s.direction === 1 ? -1 : 1) * (h % 1));
    case "spectrum":
      return rainbow(h % 1);
    case "breathe": {
      const col =
        s.count === 0 ? rainbow(Math.floor(t / 3) * 0.33) : s.colors[Math.floor(t / 3) % s.count];
      return mix(black(), col, 0.05 + 0.95 * Math.pow(Math.sin((Math.PI * t) / 3), 2));
    }
    case "reactive": {
      const d = (t * (4 - s.speed) * 0.5 + i * 0.71) % 5;
      return mix(black(), s.colors[0], Math.max(0.02, 1 - d));
    }
    case "starlight": {
      const col = s.count === 0 ? rainbow(i * 0.237) : s.colors[i % s.count];
      return mix(black(), col, Math.pow(0.5 + 0.5 * Math.cos(t * (4 - s.speed) + i * i * 1.234), 9));
    }
    default:
      return s.colors[0];
  }
}
function draw() {
  for (const el of keys) {
    const color = colorAt(+el.dataset.index, seconds + 1.15);
    const strength = s.brightness / 100;
    const c = color.map((v) => Math.round(v * strength));
    const ink = c.map((v) => Math.min(255, Math.round(v * 1.2 + 28)));
    if (Math.max(...c) < 16) ink.fill(94);
    el.style.setProperty("--ink", "rgb(" + ink + ")");
    el.style.setProperty("--glow", "rgba(" + c + ",0.58)");
  }
}
function animate() {
  clearInterval(timer);
  $("play").hidden = !animated();
  $("play").replaceChildren(icon(paused ? "play" : "pause"));
  $("play").title = paused ? "Play preview" : "Pause preview";
  $("play").setAttribute("aria-label", $("play").title);
  draw();
  if (animated() && !paused && !document.hidden)
    timer = setInterval(() => {
      seconds += 0.065;
      draw();
    }, 65);
}
document.addEventListener("visibilitychange", animate);
$("play").onclick = () => {
  paused = !paused;
  animate();
};

// Physical coordinates are in key units. The LED address is independent of the key width.
function keyboard() {
  const board = $("board");
  keys = [];
  board.replaceChildren();
  function add(row, col, label, x, w = 1, h = 1, cls = "", y = row === 0 ? 0 : row + 0.34) {
    const key = make(
      "div",
      label,
      "key " + cls + (label.length >= 4 ? " tiny" : label.length >= 2 ? " small" : ""),
    );
    key.dataset.index = row * 22 + col;
    key.title = label;
    if (cls === "logo") key.replaceChildren(document.querySelector(".mark").cloneNode(true));
    Object.assign(key.style, {
      left: (100 * (x + 0.045)) / 23 + "%",
      top: (100 * (y + 0.047)) / 6.92 + "%",
      width: (100 * (w - 0.09)) / 23 + "%",
      height: (100 * (h - 0.094)) / 6.92 + "%",
    });
    board.append(key);
    keys.push(key);
  }
  function line(row, start, x, labels) {
    for (const entry of labels) {
      const [text, w = 1, c = start, h = 1] = Array.isArray(entry) ? entry : [entry];
      add(row, c, text, x, w, h);
      start = c + 1;
      x += w;
    }
  }
  add(0, 0, "Esc", 0);
  for (let f = 0; f < 12; f++) add(0, f + 2, "F" + (f + 1), 2 + f + Math.floor(f / 4) * 0.5);
  line(0, 14, 15.5, ["Prt", "Scr", "Pau"]);
  ["◀◀", "▶Ⅱ", "▶▶", "◉"].forEach((v, i) =>
    add(0, 18 + i, v, 19 + i, 1, 1, i === 3 ? "knob" : "media"),
  );
  line(1, 0, 0, ["~", ..."1234567890", "-", "=", ["⌫", 2]]);
  line(2, 0, 0, [["Tab", 1.5], ..."QWERTYUIOP", "[", "]"]);
  if (s.iso) {
    add(3, 13, "↵", 13.75, 1.25, 2, "iso", 2.34);
    line(3, 0, 0, [["Caps", 1.75], ..."ASDFGHJKL", ";", "'", "\\"]);
    line(4, 0, 0, [["Shift", 1.25], "<"]);
  } else {
    add(2, 13, "\\", 13.5, 1.5);
    line(3, 0, 0, [["Caps", 1.75], ..."ASDFGHJKL", ";", "'", ["Enter", 2.25, 13]]);
    add(4, 0, "Shift", 0, 2.25);
  }
  line(4, 2, 2.25, [..."ZXCVBNM", ",", ".", "/", ["Shift", 2.75, 13]]);
  line(5, 0, 0, [
    ["Ctrl", 1.25],
    ["⊞", 1.25],
    ["Alt", 1.25],
    ["―", 6.25, 6],
    ["Alt", 1.25, 10],
    ["Fn", 1.25],
    ["☰", 1.25],
    ["Ctrl", 1.25],
  ]);
  line(1, 14, 15.5, ["Ins", "Home", "Pg↑"]);
  line(2, 14, 15.5, ["Del", "End", "Pg↓"]);
  add(4, 15, "↑", 16.5);
  line(5, 14, 15.5, ["←", "↓", "→"]);
  line(1, 17, 19, ["Num", "/", "×", "−"]);
  line(2, 17, 19, ["7", "8", "9", ["+", 1, 20, 2]]);
  line(3, 17, 19, ["4", "5", "6"]);
  line(4, 17, 19, ["1", "2", "3", ["↵", 1, 20, 2]]);
  line(5, 18, 19, [["0", 2], "."]);
  add(3, 14, "Logo", 11.14, 0.72, 0.56, "logo", 6.39);
  for (const el of $("layout").children)
    el.setAttribute("aria-pressed", String(s.iso) === el.dataset.iso);
}
function status(text, cls = "") {
  $("status").textContent = text;
  $("status").className = cls;
}
function changed() {
  revision++;
  status(
    !selected
      ? "Connect by USB, then rescan."
      : s.effect === "off"
        ? "Off keeps your brightness setting."
        : s.brightness === 0
          ? "Brightness is set to zero."
          : "Apply saves brightness on the keyboard.",
  );
  draw();
}
for (const opt of $("layout").children)
  opt.onclick = () => {
    s.iso = opt.dataset.iso === "true";
    keyboard();
    changed();
  };
function remember() {
  undo.push(copy(s.pixels));
  if (undo.length > 48) undo.shift();
  if ($("undo")) $("undo").disabled = false;
}
function paint(el) {
  if (!el || !el.classList.contains("key")) return;
  s.pixels[+el.dataset.index] = [...s.colors[0]];
  changed();
}
$("board").onpointerdown = (e) => {
  if (s.effect !== "paint" || e.button !== 0) return;
  const key = e.target.closest(".key");
  if (!key) return;
  if (e.altKey) {
    s.colors[0] = [...s.pixels[+key.dataset.index]];
    settings();
    return;
  }
  painting = true;
  remember();
  paint(key);
  e.preventDefault();
};
$("board").onpointerover = (e) => {
  if (painting && e.buttons === 1) paint(e.target.closest(".key"));
};
window.addEventListener("pointerup", () => (painting = false));
window.addEventListener("blur", () => (painting = false));
function undoStroke() {
  if (undo.length) {
    s.pixels = undo.pop();
    changed();
    settings();
  }
}

function colorField(i) {
  const label = i === 0 ? "Primary color" : "Secondary color";
  const field = make("div", undefined, "field");
  const chip = make("input"),
    entry = make("input");
  chip.type = "color";
  entry.type = "text";
  entry.maxLength = 7;
  entry.spellcheck = false;
  chip.setAttribute("aria-label", label);
  entry.setAttribute("aria-label", label + " hex");
  function reset() {
    entry.value = chip.value = hex(s.colors[i]);
  }
  reset();
  chip.oninput = () => {
    s.colors[i] = rgb(chip.value);
    entry.value = hex(s.colors[i]);
    changed();
  };
  entry.oninput = () => {
    if (/^#?[0-9a-f]{6}$/i.test(entry.value)) {
      s.colors[i] = rgb(entry.value);
      chip.value = hex(s.colors[i]);
      changed();
    }
  };
  entry.onblur = reset;
  entry.onfocus = () => entry.select();
  entry.onkeydown = (e) => {
    if (e.key === "Enter") entry.blur();
  };
  field.append(chip, entry);
  return field;
}
function choice(label, opts, current, fn) {
  const el = make("select");
  el.setAttribute("aria-label", label);
  for (const [key, text] of opts) el.add(new Option(text, key));
  el.value = String(current);
  el.onchange = () => fn(el.value);
  return el;
}
function segments(label, opts, current, fn) {
  const el = make("div", undefined, "segments");
  for (const [val, text] of opts) {
    const b = button(text, () => fn(val));
    b.setAttribute("aria-pressed", current === val);
    el.append(b);
  }
  const row = make("div", undefined, "line");
  row.append(make("span", label, "label"), el);
  return row;
}
function brightness() {
  $("brightness").value = s.brightness;
  $("pct").textContent = s.brightness + "%";
  $("brightness").style.setProperty("--pct", s.brightness + "%");
  $("brightness").disabled = s.effect === "off";
  document.querySelector(".brightness").style.opacity = s.effect === "off" ? 0.45 : 1;
}
$("brightness").oninput = (e) => {
  s.brightness = +e.target.value;
  brightness();
  changed();
};
function settings() {
  const mode = s.effect,
    box = $("options"),
    extra = $("extra");
  extra.replaceChildren();
  box.replaceChildren();
  const heading = {
    gradient: "Gradient colors",
    paint: "Brush color",
    static: "Color",
    reactive: "Key color",
    wave: "Wave direction",
    spectrum: "Spectrum cycle",
    off: "Lights off",
  };
  $("inspector").textContent = heading[mode] || "Colors";
  const note = (text) => box.append(make("p", text));
  if (["starlight", "breathe"].includes(mode)) {
    extra.append(
      choice(
        "Color mode",
        [
          [1, "One color"],
          [2, "Two colors"],
          [0, "Random"],
        ],
        s.count,
        (val) => {
          s.count = +val;
          settings();
          changed();
        },
      ),
    );
  }
  const count =
    mode === "gradient"
      ? 2
      : ["static", "paint", "reactive"].includes(mode)
        ? 1
        : ["starlight", "breathe"].includes(mode)
          ? s.count
          : 0;
  if (count) {
    const row = make("div", undefined, "row");
    row.append(colorField(0));
    if (count === 2)
      row.append(
        iconButton("swap", "Swap colors", () => {
          s.colors.reverse();
          settings();
          changed();
        }),
        colorField(1),
      );
    if (mode === "paint") {
      const undoBtn = button("Undo", undoStroke);
      undoBtn.id = "undo";
      undoBtn.disabled = !undo.length;
      row.append(
        button("Fill all", () => {
          remember();
          s.pixels = s.pixels.map(() => [...s.colors[0]]);
          changed();
        }),
        button("Clear", () => {
          remember();
          s.pixels = s.pixels.map(black);
          changed();
        }),
        undoBtn,
      );
    }
    box.append(row);
  }
  if (mode === "gradient" || mode === "wave") {
    const isWave = mode === "wave";
    box.append(
      segments(
        isWave ? "Travel" : "Direction",
        isWave
          ? [
              [2, "← Left"],
              [1, "Right →"],
            ]
          : [
              [1, "Horizontal"],
              [2, "Vertical"],
            ],
        s.direction,
        (v) => {
          s.direction = v;
          settings();
          changed();
        },
      ),
    );
    if (isWave) note("A rainbow moves across the keys at the keyboard’s built-in speed.");
  }
  if (mode === "paint")
    note("Click or drag on the keyboard to paint. Option-click a key to sample its color.");
  if (mode === "breathe")
    note(
      "The keyboard fades in and out using " +
        ["random colors.", "one color.", "alternating colors."][s.count],
    );
  if (mode === "starlight" || mode === "reactive") {
    box.append(
      segments(
        "Timing",
        [
          [1, "Short"],
          [2, "Medium"],
          [3, "Long"],
        ],
        s.speed,
        (v) => {
          s.speed = v;
          settings();
          changed();
        },
      ),
    );
  }
  if (mode === "spectrum") {
    box.append(make("div", undefined, "spectrum"));
    note("All keys cycle through the spectrum together. The keyboard runs the effect on its own.");
  }
  if (mode === "static") note("Use the color swatch or type a six-digit hex value to set every key.");
  if (mode === "off")
    note("Turn off all lighting. Your saved profiles and onboard brightness stay unchanged.");
  brightness();
}
function render() {
  for (const btn of $("modes").children)
    btn.setAttribute("aria-pressed", btn.dataset.mode === s.effect);
  $("board").classList.toggle("paint", s.effect === "paint");
  $("tip").textContent =
    {
      paint: "Drag to paint",
      reactive: "Simulated key presses · firmware dependent",
      starlight: "Firmware dependent",
    }[s.effect] || "";
  settings();
  animate();
}
for (const [mode, [text, color]] of Object.entries(modes)) {
  const b = button(text, () => {
    if (mode === "paint" && !brushReady) {
      s.pixels = s.pixels.map((_, i) => colorAt(i, seconds + 1.15));
      brushReady = true;
    }
    s.effect = mode;
    render();
    changed();
  });
  b.prepend(icon(mode));
  b.dataset.mode = mode;
  b.style.setProperty("--accent", color);
  $("modes").append(b);
}

// A small, typed request surface. The native side validates both RGB data and device IDs.
const pending = new Map();
let serial = 0,
  info = { links: [], notes: [], collections: [] },
  selected,
  busy = false,
  profiles = Object.create(null);
function request(op, fields = {}) {
  return new Promise((resolve, reject) => {
    const bridge = window.webkit?.messageHandlers?.widow;
    if (!bridge) {
      reject(new Error("Open WhiteWidow on your Mac to connect."));
      return;
    }
    const id = ++serial;
    const timeout = setTimeout(() => {
      pending.delete(id);
      reject(new Error("No response from macOS. Check the keyboard and rescan."));
    }, 30000);
    pending.set(id, { resolve, reject, timeout });
    bridge.postMessage(JSON.stringify({ id, op, ...fields }));
  });
}
window.receive = ({ id, data, error }) => {
  if (id === 0) {
    if (error) status(error, "error");
    else if (data.confirmed) status("Applied " + data.name + " via shortcut.", "ok");
    else status("Sent " + data.name + " without full confirmation.", "error");
    return;
  }
  const task = pending.get(id);
  if (!task) return;
  pending.delete(id);
  clearTimeout(task.timeout);
  if (error) task.reject(new Error(error));
  else task.resolve(data);
};
function showError(e) {
  status(e.message, "error");
}
function controls() {
  $("apply").disabled = busy || !selected;
  $("refresh").disabled = $("link").disabled = busy;
  $("apply").title = selected ? "Send the effect and save brightness" : "Connect a keyboard and rescan";
}
function connection() {
  selected = info.links.find((d) => d.link === $("link").value) || info.links[0];
  const receiver = selected?.link === "receiver";
  $("state").hidden = info.links.length > 1;
  $("link").hidden = info.links.length < 2;
  $("led").className = selected ? (receiver ? "experimental" : "live") : "";
  $("state").textContent = selected
    ? receiver
      ? "2.4 GHz · experimental"
      : "USB connected"
    : "Preview only";
  status(
    !selected
      ? info.notes[0] || "Connect by USB, then rescan."
      : receiver
        ? "Experimental receiver. USB is recommended."
        : "Apply saves brightness on the keyboard.",
  );
  controls();
}
async function scan() {
  if (busy) return;
  busy = true;
  controls();
  $("refresh").classList.add("spinning");
  try {
    info = await request("scan");
    const previous = selected?.link;
    $("link").replaceChildren();
    for (const device of info.links)
      $("link").add(new Option(device.link === "usb" ? "USB" : "2.4 GHz · experimental", device.link));
    if (previous && info.links.some((d) => d.link === previous)) $("link").value = previous;
    connection();
  } catch (e) {
    info = { links: [], collections: [], notes: [e.message] };
    connection();
    showError(e);
  } finally {
    busy = false;
    controls();
    $("refresh").classList.remove("spinning");
  }
}
$("refresh").onclick = scan;
$("link").onchange = connection;
$("apply").onclick = async () => {
  if (!selected || busy) return;
  busy = true;
  controls();
  status("Sending lighting…");
  const rev = revision;
  try {
    const data = await request("apply", { ...selected, scene: s });
    if (rev !== revision) status("New edits are still in preview.");
    else if (data.confirmed) status("Keyboard confirmed the effect.", "ok");
    else status("Sent without full confirmation. Check the keyboard.", "error");
  } catch (e) {
    showError(e);
  } finally {
    busy = false;
    controls();
  }
};
function dialog(title, ...nodes) {
  $("dialog").classList.toggle("wide", ["Keyboard shortcuts", "Lighting presets"].includes(title));
  $("dialogTitle").textContent = title;
  $("content").replaceChildren(...nodes);
  if (!$("dialog").open) $("dialog").showModal();
}
const closeDialog = () => $("dialog").close();
$("close").onclick = closeDialog;
$("help").onclick = () => {
  const text = info.collections
    .map(
      (d) =>
        "1532:" +
        d.product.toString(16).padStart(4, "0") +
        "  page " +
        d.page +
        "  usage " +
        d.usage +
        "  feature " +
        d.feature +
        " B",
    )
    .join("\n");
  dialog(
    "Setup & diagnostics",
    make(
      "p",
      "Plug in a USB data cable and set the switch to OFF for wired mode. For the experimental receiver, select 2.4 GHz and wake the keyboard. Bluetooth lighting is unavailable.",
    ),
    make(
      "p",
      "Quit other RGB apps. If access fails, open System Settings → Privacy & Security → Input Monitoring, allow WhiteWidow, then quit and reopen it. The app does not record keystrokes.",
    ),
    make(
      "p",
      "Apply sends the effect and stores brightness on your keyboard. Save profile keeps a copy on this Mac. Reapply after a power cycle if needed.",
    ),
    make("pre", text || "No matching HID interfaces detected."),
    button(
      "Rescan devices",
      () => {
        closeDialog();
        scan();
      },
      "primary",
    ),
  );
};
function loadScene(name, scene) {
  activeName = name;
  s = copy(scene);
  undo = [];
  brushReady = s.effect === "paint";
  keyboard();
  render();
  changed();
  closeDialog();
  status("Previewing " + name + ".");
}
function saveDialog() {
  const entry = make("input");
  entry.placeholder = "Profile name";
  entry.maxLength = 40;
  entry.value = activeName;
  entry.setAttribute("aria-label", "Profile name");
  const save = button(
    "Save profile",
    async () => {
      save.disabled = true;
      const name = entry.value.trim();
      try {
        profiles = await request("save", { name, scene: s });
        activeName = name;
        closeDialog();
        status("Saved " + name + " on this Mac.", "ok");
      } catch (e) {
        hint.textContent = e.message;
        save.disabled = false;
      }
    },
    "primary",
  );
  const hint = make("small", "Save the current preview on this Mac.");
  entry.oninput = () => {
    const name = entry.value.trim();
    save.disabled = !name;
    save.textContent = Object.hasOwn(profiles, name) ? "Update profile" : "Save profile";
  };
  entry.oninput();
  entry.onkeydown = (e) => {
    if (e.key === "Enter" && !e.isComposing) save.click();
  };
  dialog("Save profile", entry, hint, save);
  entry.focus();
  entry.select();
}
$("save").onclick = saveDialog;
function listProfiles() {
  const rows = Object.entries(profiles).map(([name, scene]) => {
    const row = make("div", undefined, "row");
    const load = button(name, () => loadScene(name, scene));
    load.prepend(icon(scene.effect));
    const remove = iconButton("trash", "Delete " + name, () => {
      const del = button(
        "Delete profile",
        async () => {
          del.disabled = true;
          try {
            profiles = await request("delete", { name });
            if (name === activeName) activeName = "";
            listProfiles();
          } catch (e) {
            closeDialog();
            showError(e);
          }
        },
        "danger",
      );
      dialog("Delete this profile?", make("p", name), del, button("Cancel", listProfiles));
    });
    row.append(load, remove);
    return row;
  });
  const hint = rows.length
    ? "Choose a profile to replace the current preview."
    : "Save a lighting setup here to use it again.";
  dialog("Profiles", make("p", hint), ...rows, button("Save current preview", saveDialog, "primary"));
}
$("profiles").onclick = async () => {
  try {
    profiles = await request("profiles");
    listProfiles();
  } catch (e) {
    showError(e);
  }
};
keyboard();
render();
request("ready")
  .then(async () => {
    await scan();
    try {
      profiles = await request("profiles");
    } catch (e) {
      showError(e);
    }
  })
  .catch((e) => {
    info.notes = [e.message];
    connection();
  });
