import test from "node:test";
import assert from "node:assert";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import pradipa from "../target/node/pradipa.js";
import { applyFix, codeWords, cursorOffset, diagramSvg, groupMessages, markedCode, rolesSvg } from "../web/diagram.js";
import { applyChange, lessons } from "../web/lessons.js";
import { sanskrit } from "../web/sanskrit.js";

const book = readFileSync("examples/book.pdp", "utf8");
const pot = JSON.parse(pradipa.compile_json(book)).cognitions[0];

test("browser and command line agree", () => {
  const cli = execFileSync("target/debug/pradipa", ["--json", "examples/book.pdp"], { encoding: "utf8" });
  assert.equal(pradipa.compile_json(book), cli.trim());
});
test("diagram has a text equivalent and both label sets", () => {
  const en = diagramSvg(pot, "en"), sa = diagramSvg(pot, "sa");
  assert.ok(en.includes('role="img"') && en.includes(pot.description));
  for (const w of ["qualifier", "inherence", "qualificand"]) assert.ok(en.includes(w));
  for (const w of ["prakāra", "samavāya", "viśeṣya"]) assert.ok(sa.includes(w));
});
test("learner text is escaped", () => {
  assert.ok(!diagramSvg({ ...pot, label: "<img src=x>" }, "en").includes("<img"));
});
test("an indirect relation shows what is in between, with a dotted line", () => {
  const code = lessons.find((l) => l.id === 11).code;
  const [stick] = JSON.parse(pradipa.compile_json(code)).cognitions;
  const en = diagramSvg(stick, "en");
  assert.equal(en.match(/class="box"/g).length, 3);
  assert.ok(en.includes("contact: man in house") && en.includes('class="relation indirect"'));
  assert.ok(diagramSvg(stick, "sa").includes("paramparā"));
  assert.ok(!diagramSvg(pot, "en").includes('class="relation indirect"'));
  const [broken] = JSON.parse(pradipa.compile_json(code.replace("man in house by contact\n", ""))).cognitions;
  assert.ok(!broken.valid && diagramSvg(broken, "en").includes("not stated: man in house"));
});
test("things that are only connected stand side by side", () => {
  const code = lessons.find((l) => l.id === 16).code;
  const [king] = JSON.parse(pradipa.compile_json(code)).cognitions;
  const svg = diagramSvg(king, "en");
  const tops = [...svg.matchAll(/class="box" x="[\d.]+" y="([\d.]+)"/g)].map((m) => m[1]);
  assert.equal(tops.length, 2);
  assert.equal(tops[0], tops[1]);
  assert.ok(svg.includes("ownedness") && diagramSvg(king, "sa").includes("svatva"));
});
test("saturation is drawn to every locus", () => {
  const code = lessons.find((l) => l.id === 19).code;
  const [two] = JSON.parse(pradipa.compile_json(code)).cognitions;
  const svg = diagramSvg(two, "en");
  assert.equal(svg.match(/class="box"/g).length, 3);
  assert.equal(svg.match(/class="relation"/g).length, 2);
  assert.ok(svg.includes("saturation") && diagramSvg(two, "sa").includes("paryāpti"));
});
test("cursor offset counts characters", () => {
  assert.equal(cursorOffset("ab\ncd", 2, 2), 4);
  assert.equal(cursorOffset("𑀅b", 1, 2), 2);
});

test("each lesson works, and its change shows the promised rule", () => {
  lessons.forEach((l, i) => assert.equal(l.id, i + 1));
  for (const l of lessons) {
    const rules = (code) => JSON.parse(pradipa.compile_json(code)).messages.map((m) => m.rule);
    assert.deepEqual(rules(l.code), l.startRules ?? [], `lesson ${l.id}`);
    assert.ok(l.code.includes(l.tryFind), `lesson ${l.id}`);
    const changed = l.code.replace(l.tryFind, l.tryReplace);
    if (l.expectPicture) {
      // The change is correct too, and what the page says about it is new.
      assert.deepEqual(rules(changed), [], `lesson ${l.id}`);
      const says = (code) => pradipa.compile_json(code).includes(l.expectPicture);
      assert.deepEqual([says(l.code), says(changed)], [false, true], `lesson ${l.id}`);
    } else {
      assert.ok(rules(changed).includes(l.expectRule), `lesson ${l.id}`);
      if (l.id >= 20) assert.equal(rules(changed).length, 1, `lesson ${l.id}`);
    }
    assert.match(l.source, /^Text \d+, pp?\. /);
  }
});

test("a lesson change keeps the learner's own work", () => {
  for (const l of lessons) {
    const mine = `# my own work\n${l.code}`;
    assert.equal(applyChange(l, mine), mine.replace(l.tryFind, l.tryReplace), `lesson ${l.id}`);
    assert.equal(applyChange(l, "substance mine"), null, `lesson ${l.id}`);
  }
});

const messagesFor = (code) => JSON.parse(pradipa.compile_json(code)).messages;

test("the wrong word is marked in the code", () => {
  const code = "substance pot\nuniversal potness\npotness in pot by contact";
  const html = markedCode(code, messagesFor(code));
  assert.equal(html.match(/<mark/g).length, 1);
  assert.ok(html.includes('<div class="row error">potness in pot by <mark>contact</mark></div>'));
  assert.ok(markedCode("pot in", messagesFor("pot in")).includes('<mark class="gap">'));
  assert.ok(!markedCode("<img>", messagesFor("<img>")).includes("<img"));
});

test("fixes edit only their own line", () => {
  const edit = (code, fix) => {
    const { start, end, text } = applyFix(code, fix);
    return code.slice(0, start) + text + code.slice(end);
  };
  assert.equal(edit("a\nb\nc", { line: 2, old: "b", new: "x" }), "a\nx\nc");
  assert.equal(edit("a\nb\nc", { line: 2, old: null, new: "x" }), "a\nx\nb\nc");
});

test("following the fixes repairs every lesson that offers them", () => {
  for (const l of lessons.filter((l) => l.id >= 4 && !l.noFix && !l.expectPicture)) {
    const broken = l.code.replace(l.tryFind, l.tryReplace);
    const { start, end, text } = applyFix(broken, messagesFor(broken).find((m) => m.fix).fix);
    const repaired = messagesFor(broken.slice(0, start) + text + broken.slice(end));
    assert.deepEqual(repaired.map((m) => m.rule), l.startRules ?? [], `lesson ${l.id}`);
  }
});

test("the same mistake on several lines is one message", () => {
  const code = lessons[1].code.replace(lessons[1].tryFind, "");
  const groups = groupMessages(messagesFor(code));
  assert.equal(groups.length, 1);
  assert.deepEqual(groups[0].also, [5, 9]);
});

test("code words in messages are separated from the text", () => {
  assert.deepEqual(codeWords("write `by contact`."), ["write ", { code: "by contact" }, "."]);
  assert.deepEqual(codeWords("no code"), ["no code"]);
});

const lesson = (id) => JSON.parse(pradipa.compile_json(lessons.find((l) => l.id === id).code));

test("delimitors, properties and their things are drawn", () => {
  const [absence] = lesson(39).structures;
  const en = rolesSvg(absence, "en");
  assert.equal(en.match(/class="delimits"/g).length, 3); // stickness, stick, house-ness
  assert.equal(en.match(/class="describes"/g).length, 1);
  assert.ok(en.includes("counter-positiveness") && en.includes(escapeForTest(absence.description)));
  assert.ok(rolesSvg(absence, "sa").includes("pratiyogitā"));
  assert.equal(rolesSvg(lesson(20).structures[0], "en").match(/class="describes"/g).length, 3);
  assert.ok(!rolesSvg({ ...absence, roles: [{ ...absence.roles[0], bearer: "<img>", described_by: [] }] }, "en").includes("<img"));
});
const escapeForTest = (text) => text.replaceAll("'", "&#39;");

test("a non-qualified cognition has two boxes and no line", () => {
  const svg = diagramSvg(lesson(44).cognitions[0], "en");
  assert.equal(svg.match(/class="box"/g).length, 2);
  assert.ok(!svg.includes('class="relation"'));
});

test("a collection has a drawing for each thing, and an awareness has one of its own", () => {
  const both = lesson(52).cognitions.find((c) => c.kind === "collection");
  assert.equal(both.parts.length, 2);
  assert.ok(diagramSvg(both.parts[1], "en").includes(">manhood<"));
  // Two separate pairs. A doubt joins everything to one qualificandness.
  assert.equal(rolesSvg(both, "en").match(/class="describes"/g).length, 2);
  const [awareness] = lesson(45).structures;
  assert.equal(rolesSvg(awareness, "en").match(/class="describes"/g).length, 1);
});

test("every label the compiler can send has words in both scripts", () => {
  for (const l of lessons) {
    const { cognitions, structures } = lesson(l.id);
    for (const item of [...cognitions, ...cognitions.flatMap((c) => c.parts), ...structures]) {
      for (const script of ["en", "sa"]) {
        const svg = (item.qualificand ? diagramSvg(item, script) : "") + (item.roles.length ? rolesSvg(item, script) : "");
        assert.ok(!/undefined|NaN|null/.test(svg), `lesson ${l.id} ${script}`);
      }
    }
  }
});

test("each lesson has its Sanskrit, in clean Devanagari", () => {
  assert.deepEqual(Object.keys(sanskrit).map(Number), lessons.map((l) => l.id));
  for (const [id, text] of Object.entries(sanskrit)) {
    assert.match(text, /^[\u0900-\u097f ,;:()[\]?+‘’“”–\n-]+$/, `Text ${id}`);
    assert.ok(text.endsWith(" ।"), `Text ${id}`);
    assert.equal(text, text.normalize("NFC"), `Text ${id}`);
    for (const [open, close] of ["‘’", "“”", "()", "[]"]) {
      assert.equal(text.split(open).length, text.split(close).length, `Text ${id}: ${open}${close}`);
    }
    // A vowel sign needs a consonant, and these are misprints of the book.
    assert.doesNotMatch(text, /(^|[^\u0915-\u0939\u093c])[\u093e-\u094d]|ध्द|पुरूष|  /, `Text ${id}`);
  }
});
test("each exercise has a hint that points to the right line", () => {
  for (const l of lessons) {
    const line = l.code.slice(0, l.code.indexOf(l.tryFind)).split("\n").length;
    assert.equal(l.hint?.match(/\bline (\d+)/i)?.[1], String(line), `lesson ${l.id}`);
    // Code in a hint is in the lesson's code before or after the change.
    const all = `${l.code}\n${applyChange(l, l.code)}`;
    for (const [, code] of l.hint.matchAll(/<code>(.*?)<\/code>/g)) assert.ok(all.includes(code), `lesson ${l.id}: ${code}`);
  }
});
