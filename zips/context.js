// Context asides: hide each <aside class="context"> behind an inline icon, and show it in a side panel.
// Without this script, the asides stay inline in the text.
(function () {
  var asides = document.querySelectorAll("aside.context");
  if (!asides.length) return;
  var root = document.documentElement;
  root.classList.add("context-js");

  var ICON = '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" focusable="false">' +
    '<circle cx="8" cy="8" r="6.75" fill="none" stroke="currentColor" stroke-width="1.5"/>' +
    '<circle cx="8" cy="4.9" r="1" fill="currentColor"/>' +
    '<path d="M8 7.2v4.6" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>';

  var panel = document.createElement("div");
  panel.id = "context-panel";
  panel.className = "context-panel";
  panel.setAttribute("role", "complementary");
  panel.setAttribute("aria-label", "Context");
  panel.tabIndex = -1;
  panel.innerHTML = '<div class="context-panel-head"><span class="context-label">Context</span>' +
    '<button type="button" class="context-close" aria-label="Close context">&times;</button></div>' +
    '<div class="context-panel-body"></div>';
  var body = panel.querySelector(".context-panel-body");
  document.body.appendChild(panel);

  var active = null;

  function close() {
    root.classList.remove("context-open");
    if (active) {
      active.setAttribute("aria-expanded", "false");
      active.focus();
      active = null;
    }
  }

  function open(button, aside) {
    if (active === button) return close();
    if (active) active.setAttribute("aria-expanded", "false");
    active = button;
    button.setAttribute("aria-expanded", "true");
    body.replaceChildren();
    aside.childNodes.forEach(function (node) {
      if (!(node.classList && node.classList.contains("context-label"))) body.appendChild(node.cloneNode(true));
    });
    root.classList.add("context-open");
    panel.focus({ preventScroll: true });
  }

  panel.querySelector(".context-close").addEventListener("click", close);
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape" && root.classList.contains("context-open")) close();
  });

  asides.forEach(function (aside) {
    var button = document.createElement("button");
    button.type = "button";
    button.className = "context-btn";
    button.setAttribute("aria-label", "Show context");
    button.setAttribute("aria-controls", "context-panel");
    button.setAttribute("aria-expanded", "false");
    button.title = "Context";
    button.innerHTML = ICON;
    button.addEventListener("click", function () { open(button, aside); });

    // The icon goes at the end of the text that the aside explains.
    var host = aside.previousElementSibling;
    while (host && host.matches("aside.context")) host = host.previousElementSibling;
    if (host && /^(UL|OL)$/.test(host.tagName) && host.lastElementChild) host = host.lastElementChild;
    if (host && /^(P|LI|DD)$/.test(host.tagName)) {
      host.appendChild(document.createTextNode(" "));
      host.appendChild(button);
    } else {
      var p = document.createElement("p");
      p.appendChild(button);
      aside.parentNode.insertBefore(p, aside);
    }
  });
})();
