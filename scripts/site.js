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
