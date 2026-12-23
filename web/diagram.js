// Drawing helpers with no page access, so Node can test them.

const LABELS = {
  en: {
    qualifier: "qualifier",
    qualificand: "qualificand",
    inherence: "inherence",
    contact: "contact",
    self_linking: "self-linking",
    indirect: "indirect relation",
    ownedness: "ownedness",
    temporal: "temporal",
    saturation: "saturation",
    contentness: "contentness",
    containerness: "containerness",
    identity: "identity",
    none: "no relation",
    locatedness: "locatedness",
    locusness: "locusness",
    counter_relatumness: "counter-relatumness",
    base_relatumness: "base-relatumness",
    counter_positiveness: "counter-positiveness",
    qualifierness: "qualifierness",
    qualificandness: "qualificandness",
    causeness: "causeness",
    effectness: "effectness",
    subjectness: "subjectness",
    probandumness: "probandumness",
    probansness: "probansness",
  },
  sa: {
    qualifier: "prakāra",
    qualificand: "viśeṣya",
    inherence: "samavāya",
    contact: "saṃyoga",
    self_linking: "svarūpa",
    indirect: "paramparā-sambandha",
    ownedness: "svatva",
    temporal: "kālika",
    saturation: "paryāpti",
    contentness: "viṣayatā",
    containerness: "viṣayitā",
    identity: "tādātmya",
    none: "nirvikalpaka",
    locatedness: "ādheyatā",
    locusness: "ādhāratā",
    counter_relatumness: "pratiyogitā",
    base_relatumness: "anuyogitā",
    counter_positiveness: "pratiyogitā",
    qualifierness: "prakāratā",
    qualificandness: "viśeṣyatā",
    causeness: "kāraṇatā",
    effectness: "kāryatā",
    subjectness: "pakṣatā",
    probandumness: "sādhyatā",
    probansness: "hetutā",
  },
};

const ENTITIES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };

export function escapeHtml(text) {
  return text.replace(/[&<>"']/g, (c) => ENTITIES[c]);
}

/** The text-area offset of a line and column, both from 1, with columns in characters. */
export function cursorOffset(text, line, column) {
  const lines = text.split("\n");
  const before = lines.slice(0, line - 1).reduce((sum, l) => sum + l.length + 1, 0);
  return before + Array.from(lines[line - 1] ?? "").slice(0, column - 1).join("").length;
}

/** The names between the two ends of an indirect relation. */
function middleNames(start, steps) {
  let at = start;
  return steps.slice(0, -1).map((s) => (at = s.what === at ? s.locus : s.what));
}

/** "known through beauty and flowerness", or nothing. */
function known(term) {
  const text = (t) => (t.through.length ? `${t.name.text} as ${t.through.map(text).join(", ")}` : t.name.text);
  return term.through.length ? `known through ${term.through.map(text).join(" and ")}` : "";
}

function svg(cognition, width, height, body) {
  const { label, description, valid } = cognition;
  const title = `${label}: ${description}${valid ? "" : " (invalid)"}`;
  return `<svg class="diagram${valid ? "" : " invalid"}" role="img" aria-label="${escapeHtml(title)}"
    viewBox="0 0 ${width} ${height}" width="${width}" height="${height}" xmlns="http://www.w3.org/2000/svg">
    ${body}
  </svg>`;
}

/** Two things that are only connected, or not related at all, side by side (pp. 54, 118). */
function sideBySide(cognition, labels) {
  const { qualifier, qualificand, relation, valid } = cognition;
  const link = `${labels[relation]}${valid ? "" : " (invalid)"}`;
  const gap = Array.from(link).length * 8 + 24;
  let x = 2;
  const box = (term, label) => {
    const note = known(term);
    const width = Math.max(110, Array.from(term.name.text).length * 11 + 28, Array.from(note).length * 7);
    const middle = x + width / 2;
    const html = `
    <rect class="box" x="${x}" y="2" width="${width}" height="48" rx="6"/>
    <text class="name" x="${middle}" y="32" text-anchor="middle">${escapeHtml(term.name.text)}</text>
    <text class="label" x="${middle}" y="74" text-anchor="middle">${label}</text>
    <text class="note" x="${middle}" y="94" text-anchor="middle">${escapeHtml(note)}</text>`;
    x += width;
    return html;
  };
  const first = box(qualifier, labels.qualifier);
  // In a non-qualified cognition nothing joins the two (p. 118).
  const line = relation === "none" ? "" : `
    <line class="relation" x1="${x}" y1="26" x2="${x + gap}" y2="26"/>
    <text class="label" x="${x + gap / 2}" y="17" text-anchor="middle">${link}</text>`;
  x += gap;
  const second = box(qualificand, labels.qualificand);
  return svg(cognition, x + 2, 102, first + line + second);
}

/** One thing above, and the several things that have it together below (p. 58). */
function shared(cognition, labels) {
  const { qualifier, qualificand, relation, valid } = cognition;
  const note = known(qualifier);
  const boxWidth = (name) => Math.max(80, Array.from(name).length * 11 + 28);
  let x = 2;
  const below = qualificand.name.group.map(({ text }) => {
    const box = { text, x, width: boxWidth(text) };
    x += box.width + 16;
    return box;
  });
  const top = boxWidth(qualifier.name.text);
  const row = Math.max(x - 16, top + 2);
  const middle = row / 2 + 1;
  const labelX = row + 28;
  const rect = (x, y, width, name) => `
    <rect class="box" x="${x}" y="${y}" width="${width}" height="48" rx="6"/>
    <text class="name" x="${x + width / 2}" y="${y + 30}" text-anchor="middle">${escapeHtml(name)}</text>`;
  const body = `
    ${below.map((b) => `<line class="relation" x1="${middle}" y1="50" x2="${b.x + b.width / 2}" y2="110"/>`).join("")}
    ${rect(middle - top / 2, 2, top, qualifier.name.text)}
    ${below.map((b) => rect(b.x, 110, b.width, b.text)).join("")}
    <text class="label" x="${labelX}" y="${note ? 22 : 31}">${labels.qualifier}</text>
    <text class="note" x="${labelX}" y="40">${escapeHtml(note)}</text>
    <text class="label" x="${labelX}" y="85">${labels[relation]}${valid ? "" : " (invalid)"}</text>
    <text class="label" x="${labelX}" y="139">${labels.qualificand}</text>`;
  return svg(cognition, labelX + Math.max(150, Array.from(note).length * 8), 160, body);
}

/**
 * One cognition as SVG: qualifier above, relation on the line, qualificand below (p. 32).
 * An indirect relation is a dotted line beside the things in between (p. 44).
 */
export function diagramSvg(cognition, script) {
  const labels = LABELS[script];
  const { qualifier, qualificand, relation, steps, valid } = cognition;
  if (qualificand.name.group.length) return shared(cognition, labels);
  if (relation === "none" || (!steps.length && !cognition.places)) return sideBySide(cognition, labels);
  const boxes = [
    { name: qualifier.name.text, label: labels.qualifier, note: known(qualifier) },
    ...middleNames(qualifier.name.text, steps).map((name) => ({ name, label: "", note: "" })),
    { name: qualificand.name.text, label: labels.qualificand, note: known(qualificand) },
  ];
  const invalid = valid ? "" : " (invalid)";
  const links = steps.length
    ? steps.map((s) => `${labels[s.relation] ?? "not stated"}: ${s.what} ${s.places ? "in" : "with"} ${s.locus}`)
    : [`${labels[relation]}${invalid}`];

  const characters = (texts) => Math.max(...texts.map((t) => Array.from(t).length));
  const left = steps.length ? 26 : 2;
  const boxWidth = Math.max(130, characters(boxes.map((b) => b.name)) * 11 + 32);
  const middle = left + boxWidth / 2;
  const labelX = left + boxWidth + 42;
  const notes = [...boxes.map((b) => b.note), ...(steps.length ? links : [])];
  const width = labelX + Math.max(130, characters(notes) * 8);
  const last = 2 + 108 * (boxes.length - 1);
  const height = last + (steps.length ? 82 : 50);

  const box = ({ name, label, note }, i) => {
    const y = 2 + 108 * i;
    return `
    <rect class="box" x="${left}" y="${y}" width="${boxWidth}" height="48" rx="6"/>
    <text class="name" x="${middle}" y="${y + 30}" text-anchor="middle">${escapeHtml(name)}</text>
    ${label && `<line class="leader" x1="${left + boxWidth + 4}" y1="${y + 24}" x2="${labelX - 8}" y2="${y + 24}"/>`}
    <text class="label" x="${labelX}" y="${y + (note ? 20 : 29)}">${label}</text>
    <text class="note" x="${labelX}" y="${y + 38}">${escapeHtml(note)}</text>`;
  };
  const link = (text, i) => {
    const y = 50 + 108 * i;
    return `
    <line class="relation" x1="${middle}" y1="${y}" x2="${middle}" y2="${y + 60}"/>
    <line class="leader" x1="${middle + 4}" y1="${y + 30}" x2="${labelX - 8}" y2="${y + 30}"/>
    <text class="label" x="${labelX}" y="${y + 35}">${escapeHtml(text)}</text>`;
  };
  const dotted = steps.length
    ? `<path class="relation indirect" d="M${left} 26 H6 V${last + 24} H${left}"/>
    <path class="relation indirect" d="M6 ${last + 70} H40"/>
    <text class="label" x="48" y="${last + 75}">${labels.indirect}${invalid}</text>`
    : "";

  return svg(cognition, width, height, boxes.map(box).join("") + links.map(link).join("") + dotted);
}

/**
 * The relational properties of an absence, inference, causation or cognition. Each stands on
 * its thing. A double arrow comes from what delimits it (p. 84), and a two-headed arrow joins
 * properties that describe each other (Text 31).
 */
export function rolesSvg(item, script) {
  const labels = LABELS[script];
  const { roles } = item;
  const long = (text) => Array.from(text).length;
  const cells = roles.map((role) => {
    // Level 0 delimits the property, level 1 delimits level 0, and so on (Text 39).
    const levels = [];
    let row = role.delimitors;
    let relation = role.relation;
    for (let depth = 0; row.length || (relation && !depth); depth++) {
      const names = row.map((d) => d.name).concat(depth === 0 && role.at ? [role.at] : []);
      levels.push({ names: names.join(" + "), relation: relation ? `by ${labels[relation]}` : "" });
      relation = row.length === 1 ? row[0].relation : null;
      row = row.flatMap((d) => d.delimited_by);
    }
    const texts = [role.bearer, labels[role.property], ...levels.map((l) => l.names)];
    const width = Math.max(150, ...texts.map((t) => long(t) * 9.5 + 28), ...levels.map((l) => 2 * long(l.relation) * 7 + 40));
    return { role, levels, width };
  });

  const placed = new Set();
  const take = (i) => (placed.has(i) ? [] : (placed.add(i), [i]));
  const bands = [];
  roles.forEach((role, i) => {
    if (placed.has(i)) return;
    bands.push({ left: take(i)[0], right: role.described_by.flatMap(take) });
  });
  const widest = (list) => Math.max(0, ...list.map((i) => cells[i].width));
  const leftWidth = widest(bands.map((b) => b.left));
  const rightWidth = widest(bands.flatMap((b) => b.right));
  const gap = rightWidth ? 54 : 0;
  const height = (list) => Math.max(0, ...list.map((i) => cells[i].levels.length)) * 64 + 118;

  const draw = (i, middle, top, room) => {
    const { role, levels } = cells[i];
    const pill = top + room - 118;
    const box = (name, y, h, style) => {
      const w = Math.max(90, long(name) * 9.5 + 22);
      return `<rect class="${style}" x="${middle - w / 2}" y="${y}" width="${w}" height="${h}" rx="${style === "property" ? h / 2 : 6}"/>
      <text class="role" x="${middle}" y="${y + h / 2 + 5}" text-anchor="middle">${escapeHtml(name)}</text>`;
    };
    const above = levels.map((level, depth) => {
      const y = pill - 64 * (depth + 1);
      const from = y + (level.names ? 34 : 20);
      return `${level.names ? box(level.names, y, 34, "delimitor") : ""}
      <path class="delimits" d="M${middle - 3} ${from} v${y + 54 - from} M${middle + 3} ${from} v${y + 54 - from} M${middle - 9} ${y + 51} l9 10 l9 -10"/>
      <text class="note" x="${middle + 14}" y="${y + 52}">${escapeHtml(level.relation)}</text>`;
    });
    return `<g${role.main ? "" : ' class="lesser"'}>${above.join("")}
      ${box(labels[role.property], pill, 34, "property")}
      <line class="relation" x1="${middle}" y1="${pill + 34}" x2="${middle}" y2="${pill + 62}"/>
      ${box(role.bearer, pill + 62, 38, "box")}</g>`;
  };

  let y = 4;
  const html = bands.map(({ left, right }) => {
    const top = y;
    const room = height([left, ...right.slice(0, 1)]);
    const x = leftWidth / 2 + 2;
    const from = top + room - 101;
    const drawn = [draw(left, x, top, room)];
    right.forEach((i, n) => {
      const space = n ? height([i]) : room;
      const to = y + space - 101;
      const half = (property) => Math.max(90, long(labels[property]) * 9.5 + 22) / 2;
      const x1 = x + half(roles[left].property) + 3;
      const x2 = leftWidth + gap + rightWidth / 2 - half(roles[i].property) - 3;
      drawn.unshift(`<line class="describes" x1="${x1}" y1="${from}" x2="${x2}" y2="${to}" marker-start="url(#head)" marker-end="url(#head)"/>`);
      drawn.push(draw(i, leftWidth + gap + rightWidth / 2, y, space));
      y += space;
    });
    if (!right.length) y += room;
    return drawn.join("");
  });
  const head = `<defs><marker id="head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
    <path class="head" d="M0 1 L9 5 L0 9 z"/></marker></defs>`;
  const about = { label: item.label, description: item.analysis ?? item.description, valid: item.valid };
  return svg(about, leftWidth + gap + rightWidth + 4, y, head + html.join(""));
}

/** The code as HTML to lay behind the text area, with each message's words marked. */
export function markedCode(text, messages) {
  const rows = text.split("\n").map((line, i) => {
    const here = messages.filter((m) => m.line === i + 1).sort((a, b) => a.column - b.column);
    if (!here.length) return `<div class="row">${escapeHtml(line)}</div>`;
    const characters = Array.from(line);
    let html = "";
    let done = 0;
    for (const m of here) {
      const start = m.column - 1;
      if (start < done) continue; // already inside another mark
      const words = characters.slice(start, start + m.length).join("");
      html += escapeHtml(characters.slice(done, start).join(""));
      html += m.length ? `<mark>${escapeHtml(words)}</mark>` : '<mark class="gap"> </mark>';
      done = start + m.length;
    }
    html += escapeHtml(characters.slice(done).join(""));
    const severity = here.some((m) => m.severity === "error") ? "error" : "hint";
    return `<div class="row ${severity}">${html}</div>`;
  });
  return rows.join("");
}

/** A fix as a text-area edit: replace start..end with text. */
export function applyFix(code, fix) {
  const start = cursorOffset(code, fix.line, 1);
  return fix.old === null
    ? { start, end: start, text: `${fix.new}\n` }
    : { start, end: start + fix.old.length, text: fix.new };
}

/** Messages with repeats folded into the first, whose `also` lists the other lines. */
export function groupMessages(messages) {
  const groups = new Map();
  for (const m of messages) {
    const first = groups.get(m.text);
    if (!first) groups.set(m.text, { ...m, also: [] });
    else if (m.line !== first.line && !first.also.includes(m.line)) first.also.push(m.line);
  }
  return [...groups.values()];
}

export function relationLabel(relation, script) {
  return LABELS[script][relation];
}

/** Splits "write `by contact`." into plain strings and { code } parts. */
export function codeWords(text) {
  return text
    .split("`")
    .map((part, i) => (i % 2 ? { code: part } : part))
    .filter((part) => part !== "");
}
