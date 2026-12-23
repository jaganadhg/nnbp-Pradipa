import init, { compile_json } from "./pkg/pradipa.js";
import {
  applyFix, codeWords, cursorOffset, diagramSvg, groupMessages, markedCode, relationLabel,
  rolesSvg,
} from "./diagram.js";
import { applyChange, lessons } from "./lessons.js";
import { editorNotes, sanskrit } from "./sanskrit.js";

const $ = (id) => document.getElementById(id);
const code = $("code");
let lesson = lessons[0];
let script = "en";
let pictures = []; // cognitions and structures
let messages = [];
let timer;

// Private browsing can block storage. The page then works without saving.
const store = {
  get(key) {
    try { return localStorage.getItem(`pradipa.${key}`); } catch { return null; }
  },
  set(key, value) {
    try { localStorage.setItem(`pradipa.${key}`, value); } catch { /* not saved */ }
  },
  remove(key) {
    try { localStorage.removeItem(`pradipa.${key}`); } catch { /* nothing saved */ }
  },
};

function element(tag, properties = {}, ...children) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

/** Marks the lines and words that messages are about. */
function showMarks(marked) {
  $("marks").innerHTML = markedCode(code.value, marked); // markedCode escapes the code
  const severity = new Map(marked.map((m) => [m.line, m.severity]));
  const numbers = code.value.split("\n").map((_, i) =>
    element("div", { textContent: i + 1, className: severity.get(i + 1) ?? "" }),
  );
  $("gutter").replaceChildren(...numbers, element("div", { textContent: " " }), element("div", { textContent: " " }));
  followScroll();
}

function followScroll() {
  $("gutter").scrollTop = code.scrollTop;
  $("marks").scrollTop = code.scrollTop;
  $("marks").scrollLeft = code.scrollLeft;
}

function showLine(m) {
  const start = cursorOffset(code.value, m.line, m.column);
  const end = cursorOffset(code.value, m.line, m.column + m.length);
  code.focus();
  code.setSelectionRange(start, end);
}

function makeFix(fix) {
  const { start, end, text } = applyFix(code.value, fix);
  code.focus();
  code.setSelectionRange(start, end);
  // execCommand is old, but it is the only edit that Undo (Ctrl+Z) can reverse.
  if (!document.execCommand("insertText", false, text)) {
    code.setRangeText(text, start, end, "end");
    save();
  }
  run();
}

/** The two things and the relation that does not hold between them. */
function sketch({ what, locus, relation }) {
  const words = relation ? `✕ by ${relationLabel(relation, script)}` : "✕ in";
  const node = element(
    "div",
    { className: "sketch" },
    element("b", { textContent: what }),
    element("span", { textContent: words }),
    element("b", { textContent: locus }),
  );
  node.setAttribute("aria-hidden", "true"); // the heading says the same
  return node;
}

function change({ old, new: replacement }) {
  const added = element("ins", { textContent: replacement.trim(), className: old === null ? "added" : "" });
  const removed = old === null ? [] : [element("del", { textContent: old.trim() })];
  return element("div", { className: "change" }, ...removed, added);
}

/** Text with its `code words` set as code. */
function prose(text) {
  return codeWords(text).map((p) => (p.code === undefined ? p : element("code", { textContent: p.code })));
}

function lineList(lines) {
  const last = lines.at(-1);
  return lines.length === 1 ? `line ${last}` : `lines ${lines.slice(0, -1).join(", ")} and ${last}`;
}

function card(m) {
  const hint = m.severity === "hint";
  const show = element("button", { type: "button", textContent: `Show line ${m.line}` });
  show.addEventListener("click", () => showLine(m));
  const actions = element("div", { className: "actions" }, show);

  const parts = [
    element("h3", {}, element("span", { className: "line", textContent: `${hint ? "Hint, line" : "Line"} ${m.line}: ` }), ...prose(m.text)),
  ];
  if (m.pair) parts.push(sketch(m.pair));
  if (m.why) parts.push(element("p", {}, ...prose(m.why)));
  if (m.also.length) parts.push(element("p", { textContent: `The same problem is on ${lineList(m.also)}.` }));
  if (m.fix) {
    parts.push(change(m.fix));
    const fix = element("button", {
      type: "button",
      className: "fix",
      textContent: m.fix.old === null ? "Add this line" : "Fix it for me",
    });
    fix.addEventListener("click", () => makeFix(m.fix));
    actions.prepend(fix);
  } else if (m.help) {
    parts.push(element("p", { textContent: "A correct one looks like this:" }));
    parts.push(element("div", { className: "change", textContent: m.help }));
  }
  parts.push(actions);
  if (m.source) parts.push(element("small", { textContent: `From the book: ${m.source}` }));
  return element("article", { className: `message ${m.severity}` }, ...parts);
}

function showMessages() {
  const groups = groupMessages(messages);
  const errors = groups.filter((m) => m.severity === "error").length;
  const hints = groups.length - errors;
  const count = (n, word) => (n ? [`${n} ${word}${n > 1 ? "s" : ""}`] : []);
  $("summary").textContent = groups.length
    ? [...count(errors, "problem"), ...count(hints, "hint")].join(" and ")
    : "No problems found.";
  $("summary").classList.toggle("good", !groups.length);
  code.setAttribute("aria-invalid", errors > 0);
  $("messages").replaceChildren(...groups.map(card));
}

function drawing(html) {
  const node = element("div");
  node.innerHTML = html; // the drawing functions escape the learner's text
  return node;
}

/** What delimits what, as a picture and in words. */
function analysis(item) {
  return [
    drawing(rolesSvg(item, script)),
    element("figcaption", { textContent: item.analysis ?? item.description }),
  ];
}

function picture(item) {
  const title = element("h3", { textContent: `“${item.label}”` });
  if (!item.qualificand) {
    if (item.valid) return element("figure", {}, title, ...analysis(item));
    const caption = `This ${item.kind} does not hold yet. See Messages.`;
    return element("figure", {}, title, element("figcaption", { textContent: caption }));
  }
  const caption = item.valid ? `${item.description}.` : "This cognition does not hold yet. See Messages.";
  // A cognition of a collection has a drawing for each of its things (Text 52).
  const drawn = item.parts.length ? item.parts : [item];
  const parts = [title, ...drawn.map((d) => drawing(diagramSvg(d, script))), element("figcaption", { textContent: caption })];
  if (item.roles.length) {
    // Delimitors are explained from Text 20 on, so earlier lessons keep them folded away.
    const open = lesson.id >= 20;
    parts.push(element("details", { open }, element("summary", { textContent: "What delimits what" }), ...analysis(item)));
  }
  return element("figure", {}, ...parts);
}

function showPicture() {
  $("picture").replaceChildren(...(pictures.length ? pictures.map(picture) : ["Nothing to draw yet."]));
}

function show(output) {
  messages = output.messages;
  const unreadable = messages.some((m) => m.rule === "syntax");
  if (!unreadable) {
    pictures = [...output.cognitions, ...output.structures].sort((a, b) => a.line - b.line);
    showPicture();
  }
  const stale = unreadable && pictures.length > 0;
  $("stale").hidden = !stale;
  $("picture").classList.toggle("stale", stale);
  const error = messages.find((m) => m.severity === "error");
  $("caution").hidden = unreadable || !error || !pictures.length;
  $("caution").textContent = error ? `Line ${error.line} still has a problem. See Messages.` : "";
  showMarks(messages);
  showMessages();
}

/** Compiles the code. While someone is typing, new problems wait until they pause. */
function run(typing = false) {
  clearTimeout(timer);
  const output = JSON.parse(compile_json(code.value));
  if (typing && output.messages.length) timer = setTimeout(show, 600, output);
  else show(output);
}

function save() {
  store.set(`code.${lesson.id}`, code.value);
}

function setCode(text) {
  code.value = text;
  run();
}

function openLesson(id) {
  lesson = lessons.find((l) => String(l.id) === String(id)) ?? lessons[0];
  $("lesson").value = lesson.id;
  $("lesson-title").textContent = lesson.title;
  $("lesson-source").textContent = lesson.source;
  $("lesson-text").innerHTML = lesson.text; // our own text from lessons.js
  $("lesson-sanskrit").replaceChildren(...sanskrit[lesson.id].split("\n\n").map((text) => {
    const p = document.createElement("p");
    p.textContent = text.replaceAll(" ।", "\u00a0।"); // a line never starts with the full stop
    return p;
  }));
  $("lesson-note").textContent = editorNotes[lesson.id] ?? "";
  $("lesson-try").textContent = lesson.tryText;
  $("lesson-hint").innerHTML = lesson.hint; // our own text from lessons.js
  $("hint").open = false;
  store.set("lesson", lesson.id);
  pictures = [];
  showPicture();
  setCode(store.get(`code.${lesson.id}`) ?? lesson.code);
}

function setTheme(dark) {
  document.documentElement.dataset.theme = dark ? "dark" : "light";
  $("theme").setAttribute("aria-pressed", dark);
}

const savedTheme = store.get("theme");
setTheme(savedTheme ? savedTheme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches);
$("theme").addEventListener("click", () => {
  const dark = document.documentElement.dataset.theme !== "dark";
  setTheme(dark);
  store.set("theme", dark ? "dark" : "light");
});

$("script").addEventListener("click", () => {
  script = script === "en" ? "sa" : "en";
  $("script").setAttribute("aria-pressed", script === "sa");
  showPicture();
  showMessages();
});

code.addEventListener("input", () => {
  save();
  showMarks([]); // the old marks may no longer line up
  clearTimeout(timer);
  timer = setTimeout(run, 150, true);
});
code.addEventListener("scroll", followScroll);

$("apply").addEventListener("click", () => {
  const question = "Your code no longer has the part this changes. Replace all of it with the lesson's changed code?";
  let changed = applyChange(lesson, code.value);
  if (changed === null) {
    if (!confirm(question)) return;
    changed = applyChange(lesson, lesson.code);
  }
  setCode(changed);
  save();
});
$("reset").addEventListener("click", () => {
  store.remove(`code.${lesson.id}`);
  setCode(lesson.code);
});

$("lesson").append(...lessons.map((l) => new Option(`${l.id}. ${l.title}`, l.id)));
$("lesson").addEventListener("change", (e) => openLesson(e.target.value));

await init();
$("loading").hidden = true;
openLesson(store.get("lesson"));
