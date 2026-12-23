// Home page filter: show only the ZIPs that contain each typed word (number, title or status).
// Without this script, the filter box stays hidden and all the lists show.
(function () {
  var box = document.getElementById("filter");
  if (!box) return;
  var input = document.getElementById("filter-input");
  var count = document.getElementById("filter-count");
  var zips = document.getElementById("zips");
  var items = [].slice.call(zips.querySelectorAll(".doclist li"));
  var groups = [].slice.call(zips.querySelectorAll(".group"));
  var folded = zips.querySelector("details.group");
  box.hidden = false;

  input.addEventListener("input", function () {
    var words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    var shown = 0;
    items.forEach(function (li) {
      var text = li.textContent.toLowerCase();
      var hit = words.every(function (w) { return text.indexOf(w) >= 0; });
      li.hidden = !hit;
      if (hit) shown += 1;
    });
    groups.forEach(function (g) { g.hidden = !g.querySelector("li:not([hidden])"); });
    if (folded) folded.open = words.length > 0;
    count.textContent = words.length ? shown + (shown === 1 ? " ZIP matches." : " ZIPs match.") : "";
  });
})();
