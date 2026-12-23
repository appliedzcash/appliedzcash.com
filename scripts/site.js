// Site chrome.

import { mountPill } from "./testnet-pill.js";

// Heading anchors: a "#" link on each section heading that has an id.
for (const heading of document.querySelectorAll("main h2[id], main h3[id]")) {
  if (heading.closest(".demo")) continue;
  const anchor = document.createElement("a");
  anchor.className = "anchor";
  anchor.href = `#${heading.id}`;
  anchor.textContent = "#";
  anchor.setAttribute("aria-label", "Link to this section");
  heading.append(anchor);
}

// "On this page" rail for long pages (10 headings or more). CSS shows it on wide screens only.
const headings = [...document.querySelectorAll("main h2[id], main h3[id]")].filter((h) => !h.closest(".demo"));
if (headings.length >= 10) {
  const nav = document.createElement("nav");
  nav.className = "toc";
  nav.setAttribute("aria-label", "On this page");
  const title = document.createElement("p");
  title.textContent = "On this page";
  const list = document.createElement("ul");
  const links = new Map();
  for (const heading of headings) {
    const item = document.createElement("li");
    if (heading.tagName === "H3") item.className = "sub";
    const link = document.createElement("a");
    link.href = `#${heading.id}`;
    link.textContent = [...heading.childNodes]
      .filter((node) => !node.classList?.contains("anchor"))
      .map((node) => node.textContent)
      .join("")
      .trim();
    item.append(link);
    list.append(item);
    links.set(heading, link);
  }
  nav.append(title, list);
  document.querySelector("main").append(nav);

  // The current section: the last heading above the top third of the screen.
  const observer = new IntersectionObserver(
    () => {
      const current = headings.findLast((h) => h.getBoundingClientRect().top < window.innerHeight / 3) ?? headings[0];
      for (const [heading, link] of links) {
        if (heading === current) link.setAttribute("aria-current", "true");
        else link.removeAttribute("aria-current");
      }
    },
    { rootMargin: "0px 0px -66% 0px" },
  );
  for (const heading of headings) observer.observe(heading);
}

mountPill(document);

// Search: a link in the header, and the "/" key opens it. The search page needs JavaScript, so this script adds the link.
{
  const nav = document.querySelector("header nav");
  const home = document.querySelector("header .site-name")?.getAttribute("href");
  if (nav && home !== null && home !== undefined) {
    const searchUrl = `${home}search/`;
    const link = document.createElement("a");
    link.href = searchUrl;
    link.className = "search-link";
    link.textContent = "Search";
    const github = nav.querySelector('a[href^="https://github.com"]');
    nav.insertBefore(link, github);
    nav.insertBefore(document.createTextNode(" "), github);
    document.addEventListener("keydown", (event) => {
      if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.target.closest?.("input, textarea, select, [contenteditable]")) return;
      event.preventDefault();
      const field = document.getElementById("search-input");
      if (field) field.focus();
      else location.href = searchUrl;
    });
  }
}

// Pages in zips/: an inline formula that is wider than its line scrolls in its own box, so the page stays at the screen width.
// KaTeX shows the math before this module runs, because its scripts come first in the head.
if (document.body.classList.contains("ste")) {
  const fit = () => {
    for (const formula of document.querySelectorAll("main .katex")) {
      if (formula.closest(".katex-display, table")) continue;
      formula.classList.remove("wide");
      formula.removeAttribute("tabindex");
      const block = formula.closest("p, li, dd, dt");
      if (!block) continue;
      // KaTeX can break a line only between the top-level parts of a formula. One part can go past the edge of the line.
      const edge = block.getBoundingClientRect().right - parseFloat(getComputedStyle(block).paddingRight) + 0.5;
      const parts = [...formula.querySelectorAll(".katex-html > .base")];
      // A part can also be narrower than its contents, so the last element of each part is examined too.
      const past = (element) => element && element.getBoundingClientRect().right > edge;
      if (parts.some((part) => past(part) || past(part.lastElementChild))) {
        formula.classList.add("wide");
        formula.tabIndex = 0; // the keyboard can scroll the box
      }
    }
  };
  let width = 0;
  const refit = () => {
    if (window.innerWidth === width) return;
    width = window.innerWidth;
    fit();
  };
  if (document.readyState === "complete") refit();
  else window.addEventListener("load", refit);
  window.addEventListener("resize", refit);
}
