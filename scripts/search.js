// Search: find the words of the query in search.json, which tools/site_index.py writes at deploy time.
// Each entry is one section of a page: u = URL path with the anchor, t = title of the page,
// h = heading of the section, k = kind of the page, p = place of the page, x = text of the section.

const KINDS = [
  ["", "All"],
  ["tutorial", "Tutorials"],
  ["how-to", "How-to"],
  ["reference", "Reference"],
  ["explanation", "Explanation"],
];
const MAX_HITS = 50;

const form = document.querySelector(".search-form");
const input = document.getElementById("search-input");
const kindInput = document.getElementById("search-kind");
const filters = document.getElementById("search-filters");
const status = document.getElementById("search-status");
const hits = document.getElementById("search-hits");

const params = new URLSearchParams(location.search);
input.value = params.get("q") || "";
kindInput.value = params.get("kind") || "";

function terms(query) {
  return query.toLowerCase().split(/[^\p{L}\p{N}_]+/u).filter(Boolean);
}

function score(entry, words) {
  const title = entry.t.toLowerCase();
  const heading = entry.h.toLowerCase();
  const text = entry.x.toLowerCase();
  const place = entry.p.toLowerCase();
  let total = 0;
  for (const word of words) {
    let points = 0;
    if (title.includes(word)) points += 10;
    if (heading.includes(word)) points += 6;
    if (place.includes(word)) points += 2;
    const count = text.split(word).length - 1;
    points += Math.min(count, 3);
    if (!points) return 0; // Each word must be in the section.
    total += points;
  }
  return total;
}

// The text around the first word of the query, with each word in <mark>.
function snippet(text, words) {
  const lower = text.toLowerCase();
  const first = Math.min(...words.map((word) => lower.indexOf(word)).filter((i) => i >= 0), text.length);
  const start = Math.max(0, first - 60);
  const end = Math.min(text.length, start + 220);
  const part = (start > 0 ? "… " : "") + text.slice(start, end) + (end < text.length ? " …" : "");
  const paragraph = document.createElement("p");
  const pattern = new RegExp(`(${words.map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})`, "giu");
  for (const [i, piece] of part.split(pattern).entries()) {
    if (!piece) continue;
    if (i % 2) {
      const mark = document.createElement("mark");
      mark.textContent = piece;
      paragraph.append(mark);
    } else {
      paragraph.append(piece);
    }
  }
  return paragraph;
}

function render(entries) {
  const words = terms(input.value);
  hits.replaceChildren();
  filters.replaceChildren();
  if (!words.length) {
    filters.hidden = true;
    status.textContent = "Type one or more words.";
    return;
  }
  const found = entries
    .map((entry) => ({ entry, points: score(entry, words) }))
    .filter((hit) => hit.points)
    .sort((a, b) => b.points - a.points);
  const counts = Object.fromEntries(KINDS.map(([kind]) => [kind, 0]));
  for (const { entry } of found) counts[entry.k] = (counts[entry.k] || 0) + 1;
  counts[""] = found.length;

  filters.hidden = false;
  for (const [kind, label] of KINDS) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = `${label} · ${counts[kind] || 0}`;
    button.setAttribute("aria-pressed", String(kindInput.value === kind));
    button.addEventListener("click", () => {
      kindInput.value = kind;
      update(entries);
    });
    filters.append(button);
  }

  const shown = found.filter(({ entry }) => !kindInput.value || entry.k === kindInput.value);
  if (!shown.length) {
    status.textContent = "No page has all these words.";
    return;
  }
  status.textContent =
    shown.length > MAX_HITS
      ? `${shown.length} sections. The first ${MAX_HITS} are below.`
      : `${shown.length} ${shown.length === 1 ? "section" : "sections"}.`;
  for (const { entry } of shown.slice(0, MAX_HITS)) {
    const item = document.createElement("li");
    const where = document.createElement("span");
    where.className = "hit-place";
    where.textContent = [entry.p, entry.k].filter(Boolean).join(" › ");
    const link = document.createElement("a");
    link.href = `../${entry.u}`;
    link.textContent = entry.h ? `${entry.t}: ${entry.h}` : entry.t;
    item.append(where, link, snippet(entry.x, words));
    hits.append(item);
  }
}

function update(entries) {
  const next = new URLSearchParams();
  if (input.value) next.set("q", input.value);
  if (kindInput.value) next.set("kind", kindInput.value);
  history.replaceState(null, "", next.size ? `?${next}` : location.pathname);
  render(entries);
}

status.textContent = "Wait";
try {
  const response = await fetch("../search.json");
  if (!response.ok) throw new Error(response.status);
  const entries = await response.json();
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    update(entries);
  });
  input.addEventListener("input", () => update(entries));
  render(entries);
} catch {
  status.textContent = "The search index did not load. Try again later.";
}
input.focus();
