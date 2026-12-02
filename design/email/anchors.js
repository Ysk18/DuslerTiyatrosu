// Gives every design frame an anchor (#M-CHAT-03, #W-ADMIN-02.no-results) and scrolls to the hash.
(function () {
  var RE = /^([MWE]-[A-Z]+-\d\d(?:\.[a-z0-9-]+)?) · /;
  function tag() {
    var walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    var n, done = 0;
    while ((n = walker.nextNode())) {
      var m = RE.exec(n.nodeValue || '');
      if (!m) continue;
      var el = n.parentElement, frame = el;
      for (var i = 0; i < 4 && frame.parentElement; i++) { frame = frame.parentElement; if (frame.style && frame.style.flex && frame.style.flex.indexOf('none') === 0) break; }
      if (!document.getElementById(m[1])) { frame.id = m[1]; frame.style.scrollMarginTop = '24px'; done++; }
      var base = m[1].split('.')[0];
      if (!document.getElementById(base)) frame.setAttribute('data-screen', base), frame.id = frame.id || base;
      if (!document.getElementById(base)) { var a = document.createElement('span'); a.id = base; frame.insertBefore(a, frame.firstChild); }
    }
    return done;
  }
  function go() { if (!location.hash) return; var t = document.getElementById(decodeURIComponent(location.hash.slice(1))); if (t) { var r = t.getBoundingClientRect(); window.scrollTo(window.scrollX + r.left - 24, window.scrollY + r.top - 24); } }
  var tries = 0;
  (function loop() { tag(); if (++tries < 20) setTimeout(loop, 500); else go(); if (tries === 4) go(); })();
  window.addEventListener('hashchange', go);
})();
