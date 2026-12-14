"use strict";

// The colors shown for rainbow firmware modes are illustrative. No timers or
// per-frame writes are needed to keep any of these effects on the keyboard.
const presets = [
  [
    "Prism wave",
    "wave",
    ["ff687e", "ffc453", "5ef5be", "4cb6ff", "ba64ff"],
    { direction: 1 },
    "Rainbow wave to the right",
  ],
  [
    "Undertow",
    "wave",
    ["ba64ff", "4cb6ff", "5ef5be", "ffc453", "ff687e"],
    { direction: 2, brightness: 45 },
    "Soft rainbow wave to the left",
  ],
  ["Ion trail", "reactive", ["37ecff", "093366", "0c1020"], { speed: 3 }, "Long cyan keypress fade"],
  [
    "Ember trail",
    "reactive",
    ["ff6b22", "961700", "200d0a"],
    { speed: 1 },
    "Short amber keypress fade",
  ],
  [
    "Polar night",
    "breathe",
    ["2bffb5", "5844ff"],
    { count: 2, brightness: 65 },
    "Mint and indigo breathing",
  ],
  ["Solar flare", "breathe", ["ff414d", "ffba24"], { count: 2 }, "Crimson and gold breathing"],
  ["Orion", "starlight", ["5589ff", "f4beff"], { count: 2, speed: 2 }, "Blue and lilac stars"],
  ["Fireflies", "starlight", ["bfff3d", "ffaf22"], { count: 2, speed: 3 }, "Lime and gold stars"],
  [
    "Color wheel",
    "spectrum",
    ["ff96b0", "fce67f", "84f5b5", "70ccff", "9b91ff"],
    { brightness: 65 },
    "Slow rainbow cycle",
  ],
  ["Candlelight", "static", ["ffac61", "ffac61"], { brightness: 32 }, "Dim warm light"],
];

$("presets").prepend(icon("starlight"));
$("presets").onclick = () => {
  const grid = make("div", undefined, "presetGrid");
  for (const [name, effect, colors, params, hint] of presets) {
    const b = button("", () => {
      const scene = { ...fresh(), effect, iso: s.iso, ...params };
      if (!["wave", "spectrum"].includes(effect)) scene.colors = colors.slice(0, 2).map(rgb);
      loadScene(name, scene);
    });
    b.dataset.preset = name;
    const strip = make("i");
    strip.style.background = "linear-gradient(100deg," + colors.map((c) => "#" + c).join(",") + ")";
    b.append(strip, make("strong", name), make("small", hint));
    grid.append(b);
  }
  dialog(
    "Lighting presets",
    make(
      "p",
      "Choose one to preview, then apply it to the keyboard. You can quit WhiteWidow after applying.",
    ),
    grid,
    make(
      "small",
      "Trails use reactive key fading. Reactive and Starlight depend on firmware. Effects may reset when you reconnect.",
    ),
  );
};

const mediaKeys = [
  [274, "Previous track"],
  [272, "Play / pause"],
  [273, "Next track"],
  [263, "Wheel click · mute"],
  [256, "Wheel up · volume +"],
  [257, "Wheel down · volume −"],
];
const fCodes = [
  122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90,
];
const functions = fCodes.map((n, i) => [
  n,
  "F" + (i + 1) + ({ 12: " · Print Screen", 13: " · Scroll Lock", 14: " · Pause" }[i] || ""),
]);
const letters = [
  0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6,
].map((n, i) => [n, String.fromCharCode(65 + i)]);
const digits = [29, 18, 19, 20, 21, 23, 22, 26, 28, 25].map((n, i) => [n, String(i)]);
const pad = [82, 83, 84, 85, 86, 87, 88, 89, 91, 92].map((n, i) => [n, "Numpad " + i]);
const navKeys = [
  [114, "Insert / Help"],
  [115, "Home"],
  [119, "End"],
  [116, "Page up"],
  [121, "Page down"],
  [117, "Delete forward"],
  [123, "← Left"],
  [124, "→ Right"],
  [125, "↓ Down"],
  [126, "↑ Up"],
];
const extraKeys = [
  [76, "Numpad Enter"],
  [67, "Numpad ×"],
  [75, "Numpad /"],
  [69, "Numpad +"],
  [78, "Numpad −"],
  [65, "Numpad ."],
  [71, "Clear"],
];
const otherKeys = [
  [49, "Space"],
  [36, "Return"],
  [48, "Tab"],
  [53, "Escape"],
  [51, "Backspace"],
  [24, "= / +"],
  [27, "−"],
  [33, "["],
  [30, "]"],
  [42, "\\"],
  [41, ";"],
  [39, "'"],
  [43, ","],
  [47, "."],
  [44, "/"],
  [50, "~"],
];
const outputs = [...letters, ...digits, ...otherKeys, ...functions, ...navKeys, ...pad, ...extraKeys];
const triggers = [
  ...mediaKeys,
  ...functions,
  ...navKeys,
  ...pad,
  ...extraKeys,
  ...letters,
  ...digits,
  ...otherKeys,
];
const names = new Map(triggers);
const mods = [
  [2, "⌃", "Control"],
  [4, "⌥", "Option"],
  [1, "⇧", "Shift"],
  [8, "⌘", "Command"],
];
function describe(chord) {
  return (
    mods
      .filter(([bit]) => bit & chord.mods)
      .map(([, symbol]) => symbol)
      .join("") + names.get(chord.code)
  );
}
function chordEditor(chord, source) {
  const row = make("div", undefined, "chord");
  const ctrl = choice(
    source ? "Trigger key" : "Output key",
    source ? triggers : outputs,
    chord.code,
    (v) => (chord.code = +v),
  );
  row.append(ctrl);
  for (const [bit, symbol, name] of mods) {
    const b = button(symbol, () => {
      chord.mods ^= bit;
      b.setAttribute("aria-pressed", !!(chord.mods & bit));
    });
    b.title = name;
    b.setAttribute("aria-label", (source ? "Trigger " : "Output ") + name);
    b.setAttribute("aria-pressed", !!(chord.mods & bit));
    row.append(b);
  }
  return row;
}
let bindings = [],
  shortcutsEnabled = false;
const shortcutStatus = (on) => {
  shortcutsEnabled = on;
  $("shortcuts").classList.toggle("active", on);
  $("shortcuts").title = on ? "Shortcuts are active for all keyboards" : "Configure shortcuts";
};
async function writeRules(next) {
  await request("savebindings", { rules: next });
  bindings = next;
}
function shortcutsDialog(edit = -1) {
  const warning = make(
    "p",
    "Shortcuts replace matching controls on all keyboards while enabled. They need Accessibility access and reset to off when WhiteWidow quits.",
  );
  const list = make("div", undefined, "bindingList");
  const report = make("small", "", "report");
  report.setAttribute("role", "status");
  const fail = (e) => {
    report.textContent = e.message;
    report.scrollIntoView({ block: "nearest" });
  };
  const known = Object.keys(profiles);
  const missing = bindings.some((b) => b.action.kind === "profile" && !known.includes(b.action.name));
  for (const [i, { trigger, action }] of bindings.entries()) {
    const line = make("div", undefined, "binding");
    const desc = action.kind === "keys" ? describe(action.chord) : "Profile · " + action.name;
    line.append(make("span", describe(trigger)), icon("apply"), make("strong", desc));
    const editButton = button("Edit", () => shortcutsDialog(i));
    const remove = iconButton("trash", "Remove " + describe(trigger), async () => {
      try {
        await writeRules(bindings.filter((_, idx) => idx !== i));
        shortcutsDialog();
      } catch (e) {
        fail(e);
      }
    });
    editButton.disabled = remove.disabled = shortcutsEnabled;
    line.append(editButton, remove);
    list.append(line);
  }
  const toggle = button(
    shortcutsEnabled ? "Disable shortcuts" : "Enable shortcuts",
    async () => {
      toggle.disabled = true;
      try {
        if (shortcutsEnabled) {
          await request("disable");
          shortcutStatus(false);
        } else {
          if (missing) throw new Error("Edit or remove shortcuts pointing to deleted profiles.");
          await request("enable", { rules: bindings, link: selected?.link ?? null });
          shortcutStatus(true);
        }
        shortcutsDialog();
      } catch (e) {
        toggle.disabled = false;
        fail(e);
      }
    },
    shortcutsEnabled ? "danger" : "primary",
  );
  toggle.disabled = !bindings.length && !shortcutsEnabled;
  const nodes = [warning];
  if (bindings.length) nodes.push(list);
  if (!shortcutsEnabled) {
    const draft =
      edit < 0
        ? { trigger: { code: 263, mods: 0 }, action: { kind: "keys", chord: { code: 49, mods: 8 } } }
        : copy(bindings[edit]);
    const output = draft.action.kind === "keys" ? draft.action.chord : { code: 49, mods: 8 };
    let profile =
      draft.action.kind === "profile" && known.includes(draft.action.name)
        ? draft.action.name
        : known[0];
    const trigger = chordEditor(draft.trigger, true);
    const target = make("div");
    const choose = choice(
      "Action",
      [
        ["keys", "Mac shortcut"],
        ["profile", "Lighting profile"],
      ],
      draft.action.kind,
      () => setTarget(),
    );
    function setTarget() {
      if (choose.value === "keys") target.replaceChildren(chordEditor(output, false));
      else if (known.length)
        target.replaceChildren(
          choice(
            "Saved profile",
            known.map((name) => [name, name]),
            profile,
            (v) => (profile = v),
          ),
        );
      else target.replaceChildren(make("small", "Save a lighting profile first, then return here."));
    }
    setTarget();
    const label = make("div", undefined, "line");
    label.append(make("span", "Action", "label"), choose);
    const form = make("div", undefined, "shortcutForm");
    form.append(
      make("span", edit < 0 ? "New trigger" : "Edit trigger", "label"),
      trigger,
      label,
      target,
    );
    nodes.push(form);
    const add = button(edit < 0 ? "Add shortcut" : "Save changes", async () => {
      if (choose.value === "profile" && !profile)
        return fail(new Error("Save a lighting profile first."));
      draft.action =
        choose.value === "keys" ? { kind: "keys", chord: output } : { kind: "profile", name: profile };
      const next = copy(bindings);
      next[edit < 0 ? bindings.length : edit] = draft;
      try {
        await writeRules(next);
        shortcutsDialog();
      } catch (e) {
        fail(e);
      }
    });
    const row = make("div", undefined, "row");
    row.append(add);
    if (edit >= 0) row.append(button("Cancel", () => shortcutsDialog()));
    nodes.push(
      make(
        "small",
        "Use modifiers with typing keys. Labels follow US key positions. Fn and hardware-only controls may not reach macOS.",
      ),
      row,
    );
    if (edit >= 0) toggle.disabled = true;
  } else {
    nodes.push(
      make(
        "small",
        "Active until you quit. Use ⌘H to hide the window. Disable shortcuts to edit them.",
      ),
    );
  }
  dialog("Keyboard shortcuts", ...nodes, report, toggle);
}
$("shortcuts").onclick = async () => {
  try {
    [bindings, profiles] = await Promise.all([request("bindings"), request("profiles")]);
    shortcutsDialog();
  } catch (e) {
    showError(e);
  }
};
